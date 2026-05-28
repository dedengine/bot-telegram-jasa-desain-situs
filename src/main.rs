mod commands;
mod config;
mod handlers;
mod messages;

use commands::Command;
use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();

    println!("BOT aktif...");

    let bot = Bot::from_env();
    let handler = dptree::entry()
    
    .branch(Update::filter_message().filter_command::<Command>().endpoint(handlers::answer))
    .branch(Update::filter_callback_query().endpoint(handlers::callback_handler));

    Dispatcher::builder(bot, handler)
    .enable_ctrlc_handler()
    .build()
    .dispatch()
    .await;
}