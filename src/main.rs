#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod logic;
#[cfg(windows)] mod app;
#[cfg(windows)] fn main(){app::run();}
#[cfg(not(windows))] fn main(){eprintln!("Virtual Desktop TOP requires Windows.");}
