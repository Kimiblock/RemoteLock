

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
		
	let logger = std::sync::Arc::new(remote_lock::logger::LoggingConfig::default());
	
	let (lock_tx, lock_rx) = tokio::sync::broadcast::channel(1);
	
	let mut monitor_workingset = tokio::task::JoinSet::new();
	
	let mut devices = vec![];
	
	for device in config.devices {
		let device = std::sync::Arc::new(device);
		
		devices.push(device.clone());
	
		monitor_workingset.spawn(
			remote_lock::monitor::monitor_device(
				device,
				system_bus.clone(),
				lock_tx.clone(),
			)
		);
	};
	
	tokio::spawn(
		remote_lock::monitor::connect::connect_on_unlock(
			devices,
			system_bus.clone(),
			logger.clone(),
		)
	);
	
	remote_lock::lock::lock_on_event(system_bus, lock_rx, &logger)
		.await
		.map_err(MainError::Lock)
		?;

	Ok(())
}
