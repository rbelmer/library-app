use serde::{Deserialize, Serialize};

use crate::data::*;

#[derive(Debug, PartialEq, Eq,Clone,Serialize,Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    id : u16,
    title: String,
    desc: String,
    author: String,
}

impl Book {
    pub fn from_id(id: u16,mut conn: PooledConn) -> Result<Self,Box<dyn std::error::Error>> {
        let members: Vec<Book> = conn.exec_map(
            "select b.id, b.title, b.description, a.alias as author from Books as b inner join libraryBorrow.Authors as a on b.authorId = a.id where b.id = ?;",
            (id,), // la virgule est obligatoire : tuple à un élément
            |(id, title, desc,author)| Book { id, title, desc,author},
        )?;

        return match members.get(0) {
            Some(m) => Ok(m.to_owned()),
            None => Err(Box::new(MissingError::new(id))),
        };
    }
}