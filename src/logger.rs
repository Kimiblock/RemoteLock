mod defaults;
mod log;

/**
	Logging configuration meant to be shared.
	
	This LoggingConfig implements Default, of which can be used at once to get the logger 
	configuration.
	
	It also implements several methods to log in-thread.
*/
pub enum LoggingConfig {
	/**
		No coloured output
	*/
	Plain,
	/**
		Coloured output
	*/
	Colour {
		pups_day:	bool,
	},
}


