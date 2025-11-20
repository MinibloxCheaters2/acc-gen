use simplelog::{format_description, ColorChoice, ConfigBuilder, TermLogger, TerminalMode};

pub use log::*;

pub fn init_logger() -> Result<(), SetLoggerError> {
    TermLogger::init(
        LevelFilter::Info,
        ConfigBuilder::new()
            .set_write_log_enable_colors(true)
            .set_time_format_custom(format_description!(
				"[hour repr:12 padding:none]:[minute] [period] \
				[offset_hour sign:mandatory]:[offset_minute]"
			))
            .set_time_offset_to_local().unwrap()
            .build(),
        TerminalMode::Stderr,
        ColorChoice::Always,
    )?;
    Ok(())
}
