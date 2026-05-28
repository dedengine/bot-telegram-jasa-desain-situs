use teloxide::utils::command::BotCommands;

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Daftar perintah BOT:")]
pub enum Command {
    #[command(description = "Memulai BOT")]
    Start,

    #[command(description = "Melihat layanan desain situs")]
    Layanan,

    #[command(description = "Melihat paket harga")]
    Harga,

    #[command(description = "Melihat format order")]
    Order,

    #[command(description = "Melihat metode pembayaran QRIS")]
    Qris,

    #[command(description = "Melihat portofolio")]
    Portofolio,

    #[command(description = "Kontak admin")]
    Kontak,

    #[command(description = "Menu admin")]
    Admin,

    #[command(description = "Melihat list order")]
    Listorder,

    #[command(description = "Melihat antrian project")]
    Antrian,

    #[command(description = "Bantuan")]
    Help,
}