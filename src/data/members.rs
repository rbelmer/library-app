use crate::data::*;

#[derive(Debug, PartialEq, Eq,Clone)]
pub struct Members {
    id:u16,
    firstname: String,
    lastname:String,
}

impl Members {
    pub fn FromId(id: u16,mut conn: Conn) -> Result<Self,Box<dyn std::error::Error>> {
        let q = conn.query_map("select id,firstname,lastname from Members where id = ?",
            |(id, firstname, lastname)| {
                Members{id,firstname,lastname}
            })?;

            return match q.get(0) {
                Some(m) => Ok(m.to_owned()),
                None => Err(Box::new(MissingError::new(id))),
            };
    }
}