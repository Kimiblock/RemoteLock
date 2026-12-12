mod defaults;

/**
	Logging configuration meant to be shared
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


