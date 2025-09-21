# Logging and Troubleshooting

## Log File Locations

Exile Tools writes detailed logs to help with troubleshooting and debugging. The logs are stored in easily accessible locations:

### Production (Release) Builds
- **Windows**: `%USERPROFILE%\Documents\exile-tools\logs\exile-tools.log`
- **Linux**: `~/Documents/exile-tools/logs/exile-tools.log`
- **macOS**: `~/Documents/exile-tools/logs/exile-tools.log`

### Development Builds
- **All platforms**: `./logs/exile-tools.log` (next to the executable)

## Opening Log Directory

You can quickly access your logs through the application:
1. Open Exile Tools settings
2. Go to "Advanced" or "Troubleshooting" section
3. Click "Open Log Directory" button
4. Your system file manager will open the log folder

## Log Content

The logs contain:
- **Application startup and shutdown events**
- **System detection information** (Wayland/X11, desktop environment)
- **Configuration loading and saving activities**
- **Clipboard monitoring events** (when items are detected)
- **Network requests** to PoE APIs (with timing information)
- **Error messages** with detailed context
- **Performance metrics** for slow operations

## Log Levels

Exile Tools uses different log levels:
- **ERROR**: Critical issues that need user attention
- **WARN**: Important events that might need attention
- **INFO**: General application activities (default for users)
- **DEBUG**: Detailed information for troubleshooting
- **TRACE**: Very detailed information for developers

## Privacy and Security

### What's Logged
- Application events and status information
- System configuration and capabilities
- Network request URLs and timing (no sensitive data)
- Error messages and performance metrics

### What's NOT Logged
- **Your account information** or login credentials
- **Chat messages** or personal communications
- **Item details** beyond basic parsing information
- **Clipboard content** beyond PoE item detection
- **Personal file paths** or system information

## Managing Log Files

### Automatic Cleanup
- Exile Tools automatically manages log files
- Only keeps the **5 most recent log files**
- Older files are automatically deleted
- Maximum log file size is naturally limited by daily rotation

### Manual Management
You can:
1. **View logs**: Open the log directory and read files with any text editor
2. **Export logs**: Use the "Export Logs" feature to create a single file
3. **Clear logs**: Delete files in the log directory if needed
4. **Disable logging**: Turn off file logging in settings (not recommended)

## Troubleshooting Common Issues

### Application Won't Start
1. Check the most recent log file for error messages
2. Look for "Failed to initialize" messages
3. Check system permissions for the log directory

### Clipboard Not Working
1. Look for "Clipboard monitor" messages in logs
2. Check for permission or access errors
3. Verify system clipboard access

### Network/API Issues
1. Search logs for "Network error" or "API error"
2. Check rate limiting messages
3. Verify internet connection and firewall settings

### Performance Issues
1. Look for "Slow operation detected" warnings
2. Check memory usage in logs
3. Monitor clipboard checking frequency

## Reporting Issues

When reporting bugs or issues:
1. **Export your logs** using the built-in export feature
2. **Include system information** (OS, desktop environment)
3. **Describe the exact steps** that led to the issue
4. **Attach the exported log file** to your bug report

The logs contain technical information that helps developers identify and fix issues quickly.

## Advanced Logging

### Environment Variables
You can control logging with environment variables:
- `RUST_LOG=debug` - Enable debug logging
- `RUST_LOG=exile_tools=trace` - Very detailed logging
- `RUST_LOG=off` - Disable all logging (not recommended)

### Log Format
Logs use a structured format:
```
2025-09-21T15:30:45.123Z INFO exile_tools::clipboard: Item detected in clipboard
2025-09-21T15:30:45.456Z DEBUG exile_tools::http: API request to poe.ninja completed in 234ms
```

Format: `[timestamp] [level] [module]: [message]`

This makes logs easy to read while providing detailed technical information for debugging.