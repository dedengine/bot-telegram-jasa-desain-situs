use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, InputFile};
use teloxide::utils::command::BotCommands;

use crate::commands::Command;
use crate::config::get_admin_id;
use crate::messages::{admin, user};

fn main_menu_keyboard() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback("📦 Layanan", "layanan"),
            InlineKeyboardButton::callback("💰 Harga", "harga"),
        ],
        vec![
            InlineKeyboardButton::callback("🧾 Order", "order"),
            InlineKeyboardButton::callback("💳 QRIS", "qris"),
        ],
        vec![
            InlineKeyboardButton::callback("🌐 Portofolio", "portofolio"),
            InlineKeyboardButton::callback("📞 Kontak", "kontak"),
        ],
    ])
}

pub async fn answer(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    let admin_id = get_admin_id();
    let user_id = msg.chat.id.0;
    let is_admin = user_id == admin_id;

    match cmd {
        Command::Start => {
            bot.send_message(msg.chat.id, user::start())
                .reply_markup(main_menu_keyboard())
                .await?;
        }

        Command::Layanan => {
            bot.send_message(msg.chat.id, user::layanan()).await?;
        }

        Command::Harga => {
            bot.send_message(msg.chat.id, user::harga()).await?;
        }

        Command::Order => {
            bot.send_message(msg.chat.id, user::order()).await?;
        }

        Command::Qris => {
            bot.send_photo(msg.chat.id, InputFile::file("assets/qris.jpeg"))
                .caption(user::qris())
                .await?;
        }

        Command::Portofolio => {
            bot.send_message(msg.chat.id, user::portofolio()).await?;
        }

        Command::Kontak => {
            bot.send_message(msg.chat.id, user::kontak()).await?;
        }

        Command::Admin => {
            if is_admin {
                bot.send_message(msg.chat.id, admin::menu()).await?;
            } else {
                bot.send_message(msg.chat.id, admin::access_denied()).await?;
            }
        }

        Command::Listorder => {
            if is_admin {
                bot.send_message(msg.chat.id, admin::list_order()).await?;
            } else {
                bot.send_message(msg.chat.id, admin::access_denied()).await?;
            }
        }

        Command::Antrian => {
            if is_admin {
                bot.send_message(msg.chat.id, admin::antrian()).await?;
            } else {
                bot.send_message(msg.chat.id, admin::access_denied()).await?;
            }
        }

        Command::Help => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string())
                .await?;
        }
    }

    Ok(())
}

pub async fn callback_handler(bot: Bot, q: CallbackQuery) -> ResponseResult<()> {
    if let Some(data) = q.data {
        if let Some(message) = q.message {
            let chat_id = message.chat().id;

            match data.as_str() {
                "layanan" => {
                    bot.send_message(chat_id, user::layanan()).await?;
                }

                "harga" => {
                    bot.send_message(chat_id, user::harga()).await?;
                }

                "order" => {
                    bot.send_message(chat_id, user::order()).await?;
                }

                "qris" => {
                    bot.send_photo(chat_id, InputFile::file("assets/qris.jpeg"))
                        .caption(user::qris())
                        .await?;
                }

                "portofolio" => {
                    bot.send_message(chat_id, user::portofolio()).await?;
                }

                "kontak" => {
                    bot.send_message(chat_id, user::kontak()).await?;
                }

                _ => {
                    bot.send_message(chat_id, "Menu tidak ditemukan.").await?;
                }
            }
        }
    }

    Ok(())
}