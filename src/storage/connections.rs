use rusqlite::Connection;

pub(crate) fn open_database()-> rusqlite::Result<Connection>{
    Connection::open("ananta.db")
}
