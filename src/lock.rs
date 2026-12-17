pub mod get_session;

#[derive(thiserror::Error, Debug)]
pub enum LockError {
	#[error("Could not get session path: {0}")]
	SessionPath(zbus::Error),
	
	#[error("Could not create session proxy: {0}")]
	ProxyCreate(zbus::Error),
	
	#[error("Could not lock session: {0}")]
	Lock(zbus::Error),
}

/**
	This public function sets up a logind connection and waits for a event to lock.
*/
pub async fn lock_on_event(
	bus:		zbus::Connection,
	mut event_rx:	tokio::sync::broadcast::Receiver<std::sync::Arc<crate::monitor::DeviceEvent>>,
	log_config:	&crate::logger::LoggingConfig,
) -> Result<(), LockError> {
	while let Ok(v) = event_rx.recv().await {
		#[cfg(debug_assertions)]
		log_config.debug(
			format!("Received event: {v}")
		);
		
		let session_path = get_session::get(&bus)
			.await
			.map_err(LockError::SessionPath)
			?;
		
		let proxy = crate::ipc::login1::proxies::SessionProxy::new(&bus, session_path)
			.await
			.map_err(LockError::ProxyCreate)
			?;
		
		proxy
			.lock()
			.await
			.map_err(LockError::Lock)
			?
	};
	
	Ok(())
}
