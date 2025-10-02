use log::{debug, error, info};

fn main() {
    env_logger::init();
    info!("info");
    debug!("debug");
    error!("error");
    println!("hello!");
}
