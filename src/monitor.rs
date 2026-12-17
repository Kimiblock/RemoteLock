mod disconnected;

/**
	The connect module implements connect-on-unlock
*/
pub mod connect;

#[derive(Debug)]
pub struct DeviceEvent {
	address:	String,
	alias:		String,
	reason:		String,
	message:	String,
}

impl std::fmt::Display for DeviceEvent {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_fmt(
			format_args!(
				"Device event: address {}, alias {}, reason: {}, message: {}",
				self.address,
				self.alias,
				self.reason,
				self.message,
			)
		)
	}
}

#[derive(thiserror::Error, Debug)]
pub enum MonitorError {
	#[error("Could not create a proxy for Bluez daemon: {0}. Please check device address and adaptor.")]
	BluezProxy(zbus::Error),
	
	#[error("Could not create a stream for disconnection: {0}")]
	DisconnectError(zbus::Error),
}

/**
	Device object path is constructed with /org/bluez/adaptor/dev_address
	
	address is device address with ":" replaced by "_" and in all caps
*/
pub fn device_path_from_config(
	device:		&crate::pref::config::Device,
) -> String {
	let device_path = {
		let mut address = String::from("/org/bluez/");
		address.push_str(&device.adaptor);
		address.push('/');
		address.push_str("dev_");
		address.push_str(
			device
				.address
				.to_uppercase()
				.replace(":", "_")
				.as_str()
		);
		address
	};
	
	device_path
}

/**
	This public function monitors for a device.
	
	It returns when the monitor is set up.
*/
pub async fn monitor_device(
	device:		std::sync::Arc<crate::pref::config::Device>,
	bus:		zbus::Connection,
	broadcast:	tokio::sync::broadcast::Sender<std::sync::Arc<DeviceEvent>>,
) -> Result<(), MonitorError> {
	let proxy = crate::ipc::bluez::proxies::Device1Proxy::new(&bus, device_path_from_config(&device))
		.await
		.map_err(MonitorError::BluezProxy)
		?;
		
	let device_alias = match proxy.device_alias().await {
		Ok(v)	=> v,
		Err(e)	=> {
			format!(
				"Could not fetch device alias for {}: {}",
				device.address,
				e,
			)
		}
	};
	
	if device.event.on_disconnect {
		let mut stream = proxy
			.receive_device_disconnected()
			.await
			.map_err(MonitorError::DisconnectError)
			?;
		
		tokio::spawn(async move {
			use futures_util::StreamExt;
		
			while let Some(v) = stream.next().await {
				let (reason, msg): (String, String) = v
					.message()
					.body()
					.deserialize()
					.expect("Could not deserialise bus signal");
				
				broadcast.send(
					DeviceEvent {
						address:	device.address.to_string(),
						alias:		device_alias.to_string(),
						reason,
						message:	msg,
					}
						.into()
				).expect("Could not send event");
			}
		});
	};
	
	Ok(())
}
