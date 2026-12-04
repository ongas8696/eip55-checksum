mod checksum;
mod keccak;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match (args.next().as_deref(), args.next(), args.next()) {
        (Some("checksum"), Some(address), None) => match checksum::checksum(&address) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: {} checksum <address>", env!("CARGO_PKG_NAME"));
            ExitCode::from(2)
        }
    }
}
