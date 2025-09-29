use colored::*;
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::sync::{LazyLock, RwLock};
use tracing::{Level, Subscriber};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Default date time format
const DEFAULT_DATETIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S%.3f";

/// Default colors for log levels
const DEFAULT_COLORS: &str = "DEBUG=cyan,INFO=green,WARN=yellow,ERROR=red";

/// Default log level format (can be customized to show [WARN] instead of WARN)
const DEFAULT_LEVEL_FORMAT: &str = "DEBUG=DEBUG,INFO=INFO,WARN=WARN,ERROR=ERROR";

/// Global state for module-specific log levels
static MODULE_LOG_LEVELS: LazyLock<Arc<RwLock<HashMap<String, Level>>>> =
    LazyLock::new(|| Arc::new(RwLock::new(HashMap::new())));

/// Get the date time format from environment variable or use default
pub fn get_datetime_format() -> String {
    env::var("LOG_DATETIME_FORMAT").unwrap_or_else(|_| DEFAULT_DATETIME_FORMAT.to_string())
}

/// Get the color configuration from environment variable or use default
pub fn get_level_colors() -> HashMap<Level, Color> {
    let colors_str = env::var("LOG_LEVEL_COLORS").unwrap_or_else(|_| DEFAULT_COLORS.to_string());

    let mut colors = HashMap::new();
    for color_mapping in colors_str.split(',') {
        if let Some((level_str, color_str)) = color_mapping.split_once('=') {
            let level = match level_str.trim().to_uppercase().as_str() {
                "DEBUG" => Level::DEBUG,
                "INFO" => Level::INFO,
                "WARN" => Level::WARN,
                "ERROR" => Level::ERROR,
                _ => continue,
            };

            let color = match color_str.trim().to_lowercase().as_str() {
                "black" => Color::Black,
                "red" => Color::Red,
                "green" => Color::Green,
                "yellow" => Color::Yellow,
                "blue" => Color::Blue,
                "magenta" => Color::Magenta,
                "cyan" => Color::Cyan,
                "white" => Color::White,
                "bright_black" => Color::BrightBlack,
                "bright_red" => Color::BrightRed,
                "bright_green" => Color::BrightGreen,
                "bright_yellow" => Color::BrightYellow,
                "bright_blue" => Color::BrightBlue,
                "bright_magenta" => Color::BrightMagenta,
                "bright_cyan" => Color::BrightCyan,
                "bright_white" => Color::BrightWhite,
                _ => Color::White,
            };

            colors.insert(level, color);
        }
    }

    // Set defaults for any missing levels
    if !colors.contains_key(&Level::DEBUG) {
        colors.insert(Level::DEBUG, Color::Cyan);
    }
    if !colors.contains_key(&Level::INFO) {
        colors.insert(Level::INFO, Color::Green);
    }
    if !colors.contains_key(&Level::WARN) {
        colors.insert(Level::WARN, Color::Yellow);
    }
    if !colors.contains_key(&Level::ERROR) {
        colors.insert(Level::ERROR, Color::Red);
    }

    colors
}

/// Get the level format configuration from environment variable or use default
pub fn get_level_formats() -> HashMap<Level, String> {
    let format_str =
        env::var("LOG_LEVEL_FORMAT").unwrap_or_else(|_| DEFAULT_LEVEL_FORMAT.to_string());

    let mut formats = HashMap::new();
    for format_mapping in format_str.split(',') {
        if let Some((level_str, format_str)) = format_mapping.split_once('=') {
            let level = match level_str.trim().to_uppercase().as_str() {
                "DEBUG" => Level::DEBUG,
                "INFO" => Level::INFO,
                "WARN" => Level::WARN,
                "ERROR" => Level::ERROR,
                _ => continue,
            };

            formats.insert(level, format_str.trim().to_string());
        }
    }

    // Set defaults for any missing levels
    if !formats.contains_key(&Level::DEBUG) {
        formats.insert(Level::DEBUG, "DEBUG".to_string());
    }
    if !formats.contains_key(&Level::INFO) {
        formats.insert(Level::INFO, "INFO".to_string());
    }
    if !formats.contains_key(&Level::WARN) {
        formats.insert(Level::WARN, "WARN".to_string());
    }
    if !formats.contains_key(&Level::ERROR) {
        formats.insert(Level::ERROR, "ERROR".to_string());
    }

    formats
}

/// Get the log level for a specific module
pub fn get_module_log_level(module: &str) -> Level {
    let levels = MODULE_LOG_LEVELS.read().expect("RwLock poisoned");
    levels.get(module).cloned().unwrap_or(Level::INFO)
}

/// Set the log level for a specific module
pub fn set_module_log_level(module: String, level: Level) {
    let mut levels = MODULE_LOG_LEVELS.write().expect("RwLock poisoned");
    levels.insert(module, level);
}

/// Custom formatter for log messages
pub struct CustomFormatter {
    datetime_format: String,
    level_colors: HashMap<Level, Color>,
    level_formats: HashMap<Level, String>,
}

impl CustomFormatter {
    pub fn new() -> Self {
        Self {
            datetime_format: get_datetime_format(),
            level_colors: get_level_colors(),
            level_formats: get_level_formats(),
        }
    }

    pub fn format(&self, level: &Level, module: &str, message: &str, thread_name: &str) -> String {
        let now: chrono::DateTime<chrono::Local> = chrono::Local::now();
        let timestamp = now.format(&self.datetime_format).to_string();

        let level_str: String = self
            .level_formats
            .get(level)
            .cloned()
            .unwrap_or_else(|| level.to_string());
        let level_str = Self::adjust_string_length(level_str.as_str(), 5);

        let color = self.level_colors.get(level).unwrap_or(&Color::White);

        let colored_level = match color {
            Color::Black => level_str.black(),
            Color::Red => level_str.red(),
            Color::Green => level_str.green(),
            Color::Yellow => level_str.yellow(),
            Color::Blue => level_str.blue(),
            Color::Magenta => level_str.magenta(),
            Color::Cyan => level_str.cyan(),
            Color::White => level_str.normal(),
            Color::BrightBlack => level_str.bright_black(),
            Color::BrightRed => level_str.bright_red(),
            Color::BrightGreen => level_str.bright_green(),
            Color::BrightYellow => level_str.bright_yellow(),
            Color::BrightBlue => level_str.bright_blue(),
            Color::BrightMagenta => level_str.bright_magenta(),
            Color::BrightCyan => level_str.bright_cyan(),
            Color::BrightWhite => level_str.bright_white(),
            Color::TrueColor { r, g, b } => {
                // For TrueColor, we'll use the closest basic color
                // This is a simplified approach - in a real application you might want
                // to use the actual RGB values
                if *r > 200 && *g < 50 && *b < 50 {
                    level_str.red()
                } else if *r < 50 && *g > 200 && *b < 50 {
                    level_str.green()
                } else if *r > 200 && *g > 200 && *b < 50 {
                    level_str.yellow()
                } else if *r < 50 && *g < 50 && *b > 200 {
                    level_str.blue()
                } else if *r > 200 && *b > 200 && *g < 50 {
                    level_str.magenta()
                } else if *r < 50 && *g > 200 && *b > 200 {
                    level_str.cyan()
                } else {
                    level_str.normal()
                }
            }
        };

        format!(
            "{} {} [{}] {} - {}",
            timestamp,
            colored_level,
            Self::adjust_string_length(thread_name, 19),
            Self::adjust_string_length(module, 27),
            message
        )
    }

    fn adjust_string_length(s: &str, target_len: usize) -> String {
        if s.len() < target_len {
            format!("{: <width$}", s, width = target_len)
        } else if s.len() > target_len {
            format!("{}...", &s[..(target_len - 3)])
        } else {
            s.to_string()
        }
    }
}

/// Custom layer that filters based on module-specific log levels
pub struct ModuleFilterLayer {
    formatter: CustomFormatter,
}

impl ModuleFilterLayer {
    pub fn new() -> Self {
        Self {
            formatter: CustomFormatter::new(),
        }
    }
}

impl<S> tracing_subscriber::Layer<S> for ModuleFilterLayer
where
    S: Subscriber,
{
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        // Get the module name from the event metadata
        let metadata = event.metadata();
        let module = metadata.target();

        // Get the log level for this module
        let module_level = get_module_log_level(module);

        // Only process events that meet the module's log level
        if metadata.level() <= &module_level {
            // Get the thread name
            let thread_name = std::thread::current()
                .name()
                .unwrap_or("unnamed")
                .to_string();

            // Format the message
            let mut message = String::new();
            let mut visitor = MessageVisitor::new(&mut message);
            event.record(&mut visitor);

            let formatted = self
                .formatter
                .format(metadata.level(), module, &message, &thread_name);

            println!("{}", formatted);
        }
    }
}

struct MessageVisitor<'a> {
    message: &'a mut String,
}

impl<'a> MessageVisitor<'a> {
    fn new(message: &'a mut String) -> Self {
        Self { message }
    }
}

impl<'a> tracing::field::Visit for MessageVisitor<'a> {
    fn record_debug(&mut self, _field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        write!(self.message, "{:?}", value).ok();
    }
}

/// Initialize the custom logging system
pub fn init_logging() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::Once;

    static INIT: Once = Once::new();

    INIT.call_once(|| {
        let registry = tracing_subscriber::registry();
        let custom_layer = ModuleFilterLayer::new();
        registry.with(custom_layer).init();
    });

    Ok(())
}

/// Example of how to modify log level display format:
/// Set environment variable LOG_LEVEL_FORMAT to customize how log levels are displayed
/// For example: LOG_LEVEL_FORMAT="WARN=[WARN],ERROR=[ERROR],INFO=INFO,DEBUG=DEBUG"
/// This would display WARN as [WARN] and ERROR as [ERROR] instead of just WARN and ERROR
pub fn example_log_level_customization() {
    // This function shows how to customize log level display
    // You can set the LOG_LEVEL_FORMAT environment variable to:
    // "WARN=[WARN],ERROR=[ERROR],INFO=INFO,DEBUG=DEBUG"
    // to display log levels in square brackets
}
