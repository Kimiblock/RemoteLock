impl super::Config {
	pub async fn get(xdg: &crate::pref::xdg::XdgDirs) -> Result<Self, ConfigError> {
		let config_path = {
			let mut path = xdg.config_home.to_path_buf();
			
			path.push("top.kimiblock.RemoteLock");
			path.push("config.toml");
			path
		};
		
		let mut file = tokio::fs::OpenOptions::new()
			.read(true)
			.write(false)
			.create(false)
			.mode(0o700)
			.open(&config_path)
			.await
			.map_err(ConfigError::OpenConfig)
			?;
			
		let config_content = {
			use tokio::io::AsyncReadExt;
			
			let mut buffer = String::new();
			
			file
				.read_to_string(&mut buffer)
				.await
				.map_err(ConfigError::ReadConfig)
				?;
			
			buffer
		};
		
		toml::from_str(&config_content)
			.map_err(ConfigError::Parse)
	}
}

#[derive(thiserror::Error, Debug)]
pub enum ConfigError {
	#[error("Could not open configuration: {0}")]
	OpenConfig(std::io::Error),
	
	#[error("Could not read configuration: {0}")]
	ReadConfig(std::io::Error),
	
	#[error("Could not parse TOML configuration: {0}")]
	Parse(toml::de::Error),
}
