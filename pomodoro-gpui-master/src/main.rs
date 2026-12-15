// composition root
// list the pieces of the application & start it
// it should stay tiny
mod app;
mod config;
mod domain;
mod infrastructure;
mod services;
mod ui;

fn main() {
    // start our logger
    tracing_subscriber::fmt::init();

    app::run();
}
