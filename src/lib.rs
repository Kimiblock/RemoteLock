pub mod errors;

/**
	The public module pref gathers user preference
*/
pub mod pref;

/**
	The logger module computes appropriate logging configuration.
	
	It also provides several logging functions.
*/
pub mod logger;

/**
	The ipc module implements various proxies for contacting remote processes, such as Login1
*/
pub mod ipc;

/**
	The monitor module implements device disconnection monitoring using ipc functions and config
*/
pub mod monitor;

/**
	The lock module is responsible for locking the session
*/
pub mod lock;
