

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), remote_lock::errors::MainError> {
	use remote_lock::errors::MainError;

	let system_bus = zbus::connection::Builder::system()
		.build()
		.await
		.map_err(MainError::SystemBusConnect)
		?;
		
	let logger = remote_lock::logger::LoggingConfig::default();

	unimplemented!()
}
