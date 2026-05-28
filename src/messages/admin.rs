pub fn menu() -> &'static str {
    "Menu Admin:\n\n\
    /listorder - Melihat list order\n\
    /antrian - Melihat antrian project"
}

pub fn list_order() -> &'static str {
    "List Order Sementara:\n\n\
    Belum ada order masuk."
}

pub fn antrian() -> &'static str {
    "Antrian Project:\n\n\
    Belum ada project aktif."
}

pub fn access_denied() -> &'static str {
    "Akses ditolak. Menu ini hanya untuk admin."
}