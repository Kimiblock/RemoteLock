pub async fn connect_on_unlock(
	devices:	Vec<std::sync::Arc<crate::pref::config::Device>>,
	bus:		zbus::Connection,
	logger:		std::sync::Arc<crate::logger::LoggingConfig>,
) {
	let bluez_proxies = {
		let mut ret = vec![];
		
		for device in devices {
			match crate::ipc::bluez::proxies::Device1Proxy::new(
				&bus,
				super::device_path_from_config(&device),
			).await {
				Ok(v)	=> ret.push(v),
				Err(e)	=> {
					logger.info(
						format!("Could not create device proxy: {e}")
					);
					continue;
				}
			}
		};
		
		ret
	};
	
	let session_path = match crate::lock::get_session::get(&bus).await {
		Ok(v)	=> v,
		Err(e)	=> {
			logger.info(
				format!("Could not get session path: {e}")
			);
			return;
		}
	};
		
	let session_proxy = match crate::ipc::login1::proxies::SessionProxy::new(&bus, session_path).await {
		Ok(v)	=> v,
		Err(e)	=> {
			logger.info(
				format!("Could not create session proxy: {e}")
			);
			return;
		}
	};
	
	let mut unlock_stream = match session_proxy.receive_unlock_signal().await {
		Ok(v)	=> v,
		Err(e)	=> {
			logger.info(
				format!("Could not create unlock signal stream: {e}")
			);
			return;
		}
	};
	
	use futures_util::StreamExt;
	
	while let Some(_) = unlock_stream.next().await {
		logger.info(
			format!("Received unlock signal")
		);
		
		for proxy in &bluez_proxies {
			match proxy.connect_device().await {
				Ok(_)	=> {}
				Err(e)	=> {
					logger.info(
						format!("Could not connect to device: {e}")
					);
				}
			}
		}
	}
}
