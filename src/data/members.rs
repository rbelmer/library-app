use crate::data::*;

#[derive(Debug, PartialEq, Eq,Clone)]
pub struct Member {
    id:u16,
    firstname: String,
    lastname:String,
}

impl Member {
    pub fn from_id(id: u16,conn: &mut PooledConn) -> Result<Self,Box<dyn std::error::Error>> {
        let members: Vec<Member> = conn.exec_map(
            "select id, firstname, lastname from Members where id = ?;",
            (id,), // la virgule est obligatoire : tuple à un élément
            |(id, firstname, lastname)| Member { id, firstname, lastname },
        )?;

        return match members.get(0) {
            Some(m) => Ok(m.to_owned()),
            None => Err(Box::new(MissingError::new(id))),
        };
    }
}