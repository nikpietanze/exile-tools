use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use reqwest::{Client, Response, Method};
use serde::{Deserialize, Serialize};
use tokio::time;
// Remove unused import

use crate::error::{ExileError, Result};

/// Configuration for HTTP client behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpConfig {
    pub user_agent: String,
    pub timeout_seconds: u64,
    pub max_redirects: u32,
    pub enable_caching: bool,
    pub cache_ttl_seconds: u64,
    pub rate_limit_requests_per_minute: u32,
    pub proxy_url: Option<String>,
    pub retry_attempts: u32,
    pub retry_delay_ms: u64,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            user_agent: "exile-tools/0.1.0".to_string(),
            timeout_seconds: 30,
            max_redirects: 5,
            enable_caching: true,
            cache_ttl_seconds: 300, // 5 minutes
            rate_limit_requests_per_minute: 60, // Conservative default
            proxy_url: None,
            retry_attempts: 3,
            retry_delay_ms: 1000,
        }
    }
}

/// Represents a cached HTTP response
#[derive(Debug, Clone)]
struct CachedResponse {
    data: Vec<u8>,
    headers: HashMap<String, String>,
    status: u16,
    timestamp: Instant,
    ttl: Duration,
}

impl CachedResponse {
    fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > self.ttl
    }
}

/// Rate limiter for API requests
#[derive(Debug)]
struct RateLimiter {
    requests: Vec<Instant>,
    max_requests: u32,
    window: Duration,
}

impl RateLimiter {
    fn new(max_requests: u32, window_minutes: u32) -> Self {
        Self {
            requests: Vec::new(),
            max_requests,
            window: Duration::from_secs(window_minutes as u64 * 60),
        }
    }

    fn can_make_request(&mut self) -> bool {
        let now = Instant::now();
        
        // Remove expired entries
        self.requests.retain(|&timestamp| now.duration_since(timestamp) < self.window);
        
        // Check if we can make another request
        self.requests.len() < self.max_requests as usize
    }

    fn record_request(&mut self) {
        self.requests.push(Instant::now());
    }

    fn time_until_next_request(&self) -> Option<Duration> {
        if self.requests.len() < self.max_requests as usize {
            return None;
        }

        // Find the oldest request that's still in the window
        if let Some(&oldest) = self.requests.first() {
            let elapsed = oldest.elapsed();
            if elapsed < self.window {
                Some(self.window - elapsed)
            } else {
                None
            }
        } else {
            None
        }
    }
}

/// HTTP client with caching, rate limiting, and API integration
pub struct HttpClient {
    client: Client,
    config: Arc<RwLock<HttpConfig>>,
    cache: Arc<RwLock<HashMap<String, CachedResponse>>>,
    rate_limiters: Arc<RwLock<HashMap<String, RateLimiter>>>,
}

impl HttpClient {
    pub fn new(config: HttpConfig) -> Result<Self> {
        let mut client_builder = Client::builder()
            .user_agent(&config.user_agent)
            .timeout(Duration::from_secs(config.timeout_seconds))
            .redirect(reqwest::redirect::Policy::limited(config.max_redirects as usize));

        // Add proxy if configured
        if let Some(ref proxy_url) = config.proxy_url {
            let proxy = reqwest::Proxy::all(proxy_url)
                .map_err(|e| ExileError::Network(format!("Invalid proxy URL: {}", e)))?;
            client_builder = client_builder.proxy(proxy);
        }

        let client = client_builder.build()
            .map_err(|e| ExileError::Network(format!("Failed to create HTTP client: {}", e)))?;

        Ok(Self {
            client,
            config: Arc::new(RwLock::new(config)),
            cache: Arc::new(RwLock::new(HashMap::new())),
            rate_limiters: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub fn update_config(&self, config: HttpConfig) -> Result<()> {
        *self.config.write() = config;
        
        // Clear cache if caching was disabled
        if !self.config.read().enable_caching {
            self.cache.write().clear();
        }
        
        Ok(())
    }

    /// Make a GET request with caching and rate limiting
    pub async fn get(&self, url: &str) -> Result<ApiResponse> {
        self.request(Method::GET, url, None, None).await
    }

    /// Make a POST request with JSON body
    pub async fn post_json(&self, url: &str, body: &serde_json::Value) -> Result<ApiResponse> {
        let json_body = serde_json::to_string(body)
            .map_err(|e| ExileError::Json(e.to_string()))?;
        
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        
        self.request(Method::POST, url, Some(json_body.into_bytes()), Some(headers)).await
    }

    /// Generic request method with full feature support
    pub async fn request(
        &self,
        method: Method,
        url: &str,
        body: Option<Vec<u8>>,
        headers: Option<HashMap<String, String>>,
    ) -> Result<ApiResponse> {
        let cache_key = format!("{}-{}", method.as_str(), url);
        
        // Check cache for GET requests
        if method == Method::GET {
            let enable_caching = self.config.read().enable_caching;
            if enable_caching {
                if let Some(cached) = self.get_from_cache(&cache_key) {
                    log::debug!("Returning cached response for {}", url);
                    return Ok(ApiResponse {
                        status: cached.status,
                        headers: cached.headers,
                        body: cached.data,
                        cached: true,
                        rate_limited: false,
                    });
                }
            }
        }

        // Check rate limiting
        let domain = self.extract_domain(url)?;
        if !self.check_rate_limit(&domain).await? {
            return Ok(ApiResponse {
                status: 429,
                headers: HashMap::new(),
                body: b"Rate limited".to_vec(),
                cached: false,
                rate_limited: true,
            });
        }

        // Build the request
        let mut request_builder = self.client.request(method.clone(), url);

        if let Some(body_data) = body {
            request_builder = request_builder.body(body_data);
        }

        if let Some(header_map) = headers {
            for (key, value) in header_map {
                request_builder = request_builder.header(&key, &value);
            }
        }

        // Execute request with retry logic
        let response = self.execute_with_retry(request_builder).await?;
        
        // Record successful request for rate limiting
        self.record_request(&domain);

        // Extract response data
        let status = response.status().as_u16();
        let response_headers: HashMap<String, String> = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (name.to_string(), value.to_str().unwrap_or("").to_string())
            })
            .collect();

        let body_bytes = response.bytes().await
            .map_err(|e| ExileError::Network(format!("Failed to read response body: {}", e)))?
            .to_vec();

        // Cache successful GET responses
        if method == Method::GET && status == 200 {
            let enable_caching = self.config.read().enable_caching;
            if enable_caching {
                self.cache_response(&cache_key, &body_bytes, &response_headers, status);
            }
        }

        Ok(ApiResponse {
            status,
            headers: response_headers,
            body: body_bytes,
            cached: false,
            rate_limited: false,
        })
    }

    async fn execute_with_retry(&self, request_builder: reqwest::RequestBuilder) -> Result<Response> {
        let (max_attempts, retry_delay) = {
            let config = self.config.read();
            (config.retry_attempts, Duration::from_millis(config.retry_delay_ms))
        };

        let mut last_error = None;

        for attempt in 0..=max_attempts {
            // Clone the request for retry attempts
            let request = request_builder.try_clone()
                .ok_or_else(|| ExileError::Network("Request cannot be cloned for retry".to_string()))?;

            match request.send().await {
                Ok(response) => {
                    if response.status().is_success() || response.status().is_client_error() {
                        return Ok(response);
                    }
                    
                    // Server error - might be worth retrying
                    if attempt < max_attempts {
                        log::warn!("HTTP request failed with status {}, retrying in {:?}", 
                                 response.status(), retry_delay);
                        time::sleep(retry_delay).await;
                        continue;
                    }
                    
                    return Err(ExileError::Network(format!("HTTP request failed with status: {}", response.status())));
                }
                Err(e) => {
                    last_error = Some(e);
                    
                    if attempt < max_attempts {
                        log::warn!("HTTP request error, retrying in {:?}: {}", retry_delay, last_error.as_ref().unwrap());
                        time::sleep(retry_delay).await;
                        continue;
                    }
                }
            }
        }

        Err(ExileError::Network(format!("HTTP request failed after {} attempts: {}", 
                                      max_attempts + 1, 
                                      last_error.unwrap())))
    }

    fn extract_domain(&self, url: &str) -> Result<String> {
        let parsed = url::Url::parse(url)
            .map_err(|e| ExileError::Network(format!("Invalid URL: {}", e)))?;
        
        Ok(parsed.host_str()
           .ok_or_else(|| ExileError::Network("URL has no host".to_string()))?
           .to_string())
    }

    async fn check_rate_limit(&self, domain: &str) -> Result<bool> {
        let mut rate_limiters = self.rate_limiters.write();
        
        let rate_limiter = rate_limiters.entry(domain.to_string()).or_insert_with(|| {
            let config = self.config.read();
            RateLimiter::new(config.rate_limit_requests_per_minute, 1)
        });

        if rate_limiter.can_make_request() {
            Ok(true)
        } else {
            if let Some(wait_time) = rate_limiter.time_until_next_request() {
                log::warn!("Rate limited for domain {}, need to wait {:?}", domain, wait_time);
            }
            Ok(false)
        }
    }

    fn record_request(&self, domain: &str) {
        let mut rate_limiters = self.rate_limiters.write();
        if let Some(rate_limiter) = rate_limiters.get_mut(domain) {
            rate_limiter.record_request();
        }
    }

    fn get_from_cache(&self, cache_key: &str) -> Option<CachedResponse> {
        let cache = self.cache.read();
        if let Some(cached) = cache.get(cache_key) {
            if !cached.is_expired() {
                return Some(cached.clone());
            }
        }
        None
    }

    fn cache_response(&self, cache_key: &str, body: &[u8], headers: &HashMap<String, String>, status: u16) {
        let config = self.config.read();
        let ttl = Duration::from_secs(config.cache_ttl_seconds);
        drop(config);

        let cached = CachedResponse {
            data: body.to_vec(),
            headers: headers.clone(),
            status,
            timestamp: Instant::now(),
            ttl,
        };

        self.cache.write().insert(cache_key.to_string(), cached);
    }

    /// Clear expired cache entries
    pub fn cleanup_cache(&self) {
        let mut cache = self.cache.write();
        cache.retain(|_, cached| !cached.is_expired());
    }

    /// Get cache statistics
    pub fn get_cache_stats(&self) -> CacheStats {
        let cache = self.cache.read();
        let total_entries = cache.len();
        let expired_entries = cache.values().filter(|cached| cached.is_expired()).count();
        
        CacheStats {
            total_entries,
            expired_entries,
            active_entries: total_entries - expired_entries,
        }
    }

    /// Get rate limiting status for all domains
    pub fn get_rate_limit_status(&self) -> HashMap<String, RateLimitStatus> {
        let rate_limiters = self.rate_limiters.read();
        let mut status = HashMap::new();
        
        for (domain, limiter) in rate_limiters.iter() {
            status.insert(domain.clone(), RateLimitStatus {
                requests_made: limiter.requests.len(),
                max_requests: limiter.max_requests,
                time_until_reset: limiter.time_until_next_request(),
            });
        }
        
        status
    }
}

/// Response from HTTP client with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub cached: bool,
    pub rate_limited: bool,
}

impl ApiResponse {
    /// Get response body as string
    pub fn text(&self) -> Result<String> {
        String::from_utf8(self.body.clone())
            .map_err(|e| ExileError::Network(format!("Invalid UTF-8 in response: {}", e)))
    }

    /// Parse response body as JSON
    pub fn json<T: for<'de> Deserialize<'de>>(&self) -> Result<T> {
        let text = self.text()?;
        serde_json::from_str(&text)
            .map_err(|e| ExileError::Json(format!("Failed to parse JSON response: {}", e)))
    }

    /// Check if response indicates success
    pub fn is_success(&self) -> bool {
        self.status >= 200 && self.status < 300
    }

    /// Check if response was from cache
    pub fn is_cached(&self) -> bool {
        self.cached
    }

    /// Check if request was rate limited
    pub fn is_rate_limited(&self) -> bool {
        self.rate_limited
    }
}

/// Cache statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct CacheStats {
    pub total_entries: usize,
    pub expired_entries: usize,
    pub active_entries: usize,
}

/// Rate limiting status for a domain
#[derive(Debug, Serialize, Deserialize)]
pub struct RateLimitStatus {
    pub requests_made: usize,
    pub max_requests: u32,
    pub time_until_reset: Option<Duration>,
}

/// Path of Exile API integration
pub struct PoEApiClient {
    http_client: Arc<HttpClient>,
}

impl PoEApiClient {
    pub fn new(http_client: Arc<HttpClient>) -> Self {
        Self { http_client }
    }

    /// Get item data from poe.ninja API
    pub async fn get_ninja_prices(&self, league: &str, item_type: &str) -> Result<NinjaPriceData> {
        let url = format!("https://poe.ninja/api/data/itemoverview?league={}&type={}", league, item_type);
        
        log::debug!("Fetching ninja prices: {}", url);
        let response = self.http_client.get(&url).await?;
        
        if !response.is_success() {
            return Err(ExileError::Network(format!("poe.ninja API error: {}", response.status)));
        }

        response.json()
    }

    /// Search official PoE trade API
    pub async fn search_official_trade(
        &self, 
        league: &str, 
        query: &TradeSearchQuery
    ) -> Result<TradeSearchResult> {
        let search_url = format!("https://www.pathofexile.com/api/trade/search/{}", league);
        
        log::debug!("Searching official trade API: {}", search_url);
        let response = self.http_client.post_json(&search_url, &serde_json::to_value(query)?).await?;
        
        if !response.is_success() {
            return Err(ExileError::Network(format!("Official trade API error: {}", response.status)));
        }

        response.json()
    }

    /// Fetch specific trade listings by ID
    pub async fn fetch_trade_listings(
        &self,
        query_id: &str,
        listing_ids: &[String],
    ) -> Result<TradeListingsResult> {
        let ids_param = listing_ids.join(",");
        let url = format!("https://www.pathofexile.com/api/trade/fetch/{}?query={}", ids_param, query_id);
        
        log::debug!("Fetching trade listings: {}", url);
        let response = self.http_client.get(&url).await?;
        
        if !response.is_success() {
            return Err(ExileError::Network(format!("Trade listings API error: {}", response.status)));
        }

        response.json()
    }
}

// API data structures for PoE integration
#[derive(Debug, Serialize, Deserialize)]
pub struct NinjaPriceData {
    pub lines: Vec<NinjaItem>,
    pub currency_details: Option<Vec<NinjaCurrency>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NinjaItem {
    pub id: u32,
    pub name: String,
    pub icon: String,
    #[serde(rename = "chaosValue")]
    pub chaos_value: f64,
    #[serde(rename = "exaltedValue")]
    pub exalted_value: Option<f64>,
    pub count: Option<u32>,
    pub details_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NinjaCurrency {
    pub id: u32,
    pub icon: String,
    pub name: String,
    #[serde(rename = "poeTradeId")]
    pub poe_trade_id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeSearchQuery {
    pub query: TradeQuery,
    pub sort: TradeSortOptions,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeQuery {
    pub name: Option<String>,
    pub type_name: Option<String>,
    pub stats: Vec<TradeStatFilter>,
    pub filters: TradeFilters,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeStatFilter {
    pub id: String,
    pub value: TradeStatValue,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeStatValue {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeFilters {
    pub item_filters: Option<ItemFilters>,
    pub socket_filters: Option<SocketFilters>,
    pub req_filters: Option<RequirementFilters>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemFilters {
    pub quality: Option<TradeStatValue>,
    pub item_level: Option<TradeStatValue>,
    pub corrupted: Option<BooleanFilter>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SocketFilters {
    pub sockets: Option<SocketFilter>,
    pub links: Option<TradeStatValue>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SocketFilter {
    pub r: Option<u32>, // Red sockets
    pub g: Option<u32>, // Green sockets  
    pub b: Option<u32>, // Blue sockets
    pub w: Option<u32>, // White sockets
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RequirementFilters {
    pub lvl: Option<TradeStatValue>,
    pub str: Option<TradeStatValue>,
    pub dex: Option<TradeStatValue>,
    pub int: Option<TradeStatValue>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BooleanFilter {
    pub option: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeSortOptions {
    pub price: Option<String>, // "asc" or "desc"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeSearchResult {
    pub id: String,
    pub complexity: Option<u32>,
    pub result: Vec<String>,
    pub total: u32,
    pub inexact: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeListingsResult {
    pub result: Vec<TradeListing>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeListing {
    pub id: String,
    pub listing: TradeListingData,
    pub item: TradeItem,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeListingData {
    pub method: String,
    pub indexed: String,
    pub stash: Option<TradeStash>,
    pub whisper: String,
    pub account: TradeAccount,
    pub price: Option<TradePrice>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeStash {
    pub name: String,
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeAccount {
    pub name: String,
    pub online: Option<TradeOnlineStatus>,
    pub language: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeOnlineStatus {
    pub league: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradePrice {
    #[serde(rename = "type")]
    pub price_type: String,
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeItem {
    pub verified: bool,
    pub w: u32,
    pub h: u32,
    pub icon: String,
    pub support: Option<bool>,
    pub stack_size: Option<u32>,
    pub max_stack_size: Option<u32>,
    pub league: String,
    pub id: String,
    pub name: String,
    pub type_line: String,
    pub identified: bool,
    pub corrupted: Option<bool>,
    pub properties: Option<Vec<TradeItemProperty>>,
    pub requirements: Option<Vec<TradeItemRequirement>>,
    pub explicit_mods: Option<Vec<String>>,
    pub implicit_mods: Option<Vec<String>>,
    pub crafted_mods: Option<Vec<String>>,
    pub enchant_mods: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeItemProperty {
    pub name: String,
    pub values: Vec<Vec<serde_json::Value>>,
    #[serde(rename = "displayMode")]
    pub display_mode: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeItemRequirement {
    pub name: String,
    pub values: Vec<Vec<serde_json::Value>>,
    #[serde(rename = "displayMode")]
    pub display_mode: Option<u32>,
}

// Add url dependency
use url;

// Tauri command implementations
#[tauri::command]
pub async fn http_get(
    url: String,
    http_state: tauri::State<'_, Arc<HttpClient>>,
) -> Result<ApiResponse> {
    http_state.get(&url).await
}

#[tauri::command]
pub async fn http_post_json(
    url: String,
    body: serde_json::Value,
    http_state: tauri::State<'_, Arc<HttpClient>>,
) -> Result<ApiResponse> {
    http_state.post_json(&url, &body).await
}

#[tauri::command]
pub async fn get_cache_stats(
    http_state: tauri::State<'_, Arc<HttpClient>>,
) -> Result<CacheStats> {
    Ok(http_state.get_cache_stats())
}

#[tauri::command]
pub async fn cleanup_http_cache(
    http_state: tauri::State<'_, Arc<HttpClient>>,
) -> Result<()> {
    http_state.cleanup_cache();
    Ok(())
}

#[tauri::command]
pub async fn get_rate_limit_status(
    http_state: tauri::State<'_, Arc<HttpClient>>,
) -> Result<HashMap<String, RateLimitStatus>> {
    Ok(http_state.get_rate_limit_status())
}

// PoE API specific commands
#[tauri::command]
pub async fn fetch_ninja_prices(
    league: String,
    item_type: String,
    poe_api_state: tauri::State<'_, Arc<PoEApiClient>>,
) -> Result<NinjaPriceData> {
    poe_api_state.get_ninja_prices(&league, &item_type).await
}

#[tauri::command]
pub async fn search_trade(
    league: String,
    query: TradeSearchQuery,
    poe_api_state: tauri::State<'_, Arc<PoEApiClient>>,
) -> Result<TradeSearchResult> {
    poe_api_state.search_official_trade(&league, &query).await
}

#[tauri::command]
pub async fn fetch_trade_listings(
    query_id: String,
    listing_ids: Vec<String>,
    poe_api_state: tauri::State<'_, Arc<PoEApiClient>>,
) -> Result<TradeListingsResult> {
    poe_api_state.fetch_trade_listings(&query_id, &listing_ids).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiter() {
        let mut limiter = RateLimiter::new(5, 1); // 5 requests per minute
        
        // Should allow first 5 requests
        for _ in 0..5 {
            assert!(limiter.can_make_request());
            limiter.record_request();
        }
        
        // Should block 6th request
        assert!(!limiter.can_make_request());
    }

    #[test]
    fn test_cache_expiration() {
        let cached = CachedResponse {
            data: vec![1, 2, 3],
            headers: HashMap::new(),
            status: 200,
            timestamp: Instant::now() - Duration::from_secs(10),
            ttl: Duration::from_secs(5),
        };
        
        assert!(cached.is_expired());
    }

    #[test]
    fn test_api_response_parsing() {
        let response = ApiResponse {
            status: 200,
            headers: HashMap::new(),
            body: b"{\"test\": \"value\"}".to_vec(),
            cached: false,
            rate_limited: false,
        };
        
        assert!(response.is_success());
        assert_eq!(response.text().unwrap(), "{\"test\": \"value\"}");
        
        let json: serde_json::Value = response.json().unwrap();
        assert_eq!(json["test"], "value");
    }

    #[tokio::test]
    async fn test_http_client_creation() {
        let config = HttpConfig::default();
        let client = HttpClient::new(config);
        assert!(client.is_ok());
    }
}