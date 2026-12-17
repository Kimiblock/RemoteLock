

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), remote_lock::errors::MainError> {
	use remote_lock::errors::MainError;
	
	let xdg = remote_lock::pref::xdg::XdgDirs::get()
		.await
		.map_err(MainError::Xdg)
		?;
	
	let config = remote_lock::pref::config::Config::get(
		&xdg
	)
		.await
		.map_err(MainError::Config)
		?;

	let system_bus = zbus::connection::Builder::system()
		.build()
		.await
		.map_err(MainError::SystemBusConnect)
		?;
		
	let logger = remote_lock::logger::LoggingConfig::default();
	
	let (tx, rx) = tokio::sync::broadcast::channel(1);
	
	let mut monitor_workingset = tokio::task::JoinSet::new();
	
	for device in config.devices {
		monitor_workingset.spawn(
			remote_lock::monitor::monitor_device(
				device,
				system_bus.clone(),
				tx.clone(),
			)
		);
	};
	
	remote_lock::lock::lock_on_event(system_bus, rx, &logger)
		.await
		.map_err(MainError::Lock)
		?;

	Ok(())
}
