use std::time::{self, SystemTime};
use serde::{Deserialize, Serialize};
use crate::data::*;

type Result<T> =  std::result::Result<T,Box<dyn std::error::Error>>;

#[derive(Debug, PartialEq,Clone,Serialize,Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Loan {
    id: Option<u16>,
    date: Option<time::SystemTime>,
    book_id: u16,
    member_id: u16,
}

impl Loan {
    pub fn new(book_id: u16,member_id: u16, date: Option<SystemTime>) -> Self {
        Self {
            id: None,
            date,
            book_id,
            member_id,
        }
    }

    pub fn register(&self,conn:&mut PooledConn) -> Result<Vec<u16>> {
        let x: Vec<u16> = conn.exec("insert into Loans (bookId, memberId) value (?,?)", (self.book_id,self.member_id))?;
        return Ok(x);
    }
}