impl Default for super::LoggingConfig {
	fn default() -> Self {
		if ! is_terminal() {
			Self::Plain
		} else if ! is_colour() {
			Self::Plain
		} else {
			super::LoggingConfig::Colour { pups_day: is_pups_day() }
		}
	}
}

/**
	Use the nix crate to get termios struct from stdin
*/
fn is_terminal() -> bool {
	use std::os::fd::AsFd;

	match nix::sys::termios::tcgetattr(std::io::stdin().as_fd()) {
		Ok(_)	=> true,
		Err(_)	=> false,
	}
}

/**
	Does the client want coloured output?
*/
fn is_colour() -> bool {
	match std::env::var("NO_COLOR") {
		Ok(v)	=> {
			if v.is_empty() {
				true
			} else {
				false
			}
		}
		Err(_)	=> {
			true
		}
	}
}

fn is_pups_day() -> bool {
	let time = jiff::ZonedDateTime::now();
	if time.month() == 12 && time.day() == 25 {
		true
	} else {
		false
	}
}
