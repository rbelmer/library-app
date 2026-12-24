use crate::data::*;

#[derive(Debug, PartialEq,Clone)]
pub struct Member {
    id:u16,
    firstname: String,
    lastname:String,

    fine: f64,
    loaned_books_count: u8,
}
impl Member {
    pub fn from_id(id: u16,conn: &mut PooledConn) -> Result<Self,Box<dyn std::error::Error>> {
        let stmt = 
        "SELECT m.id,m.firstname,m.lastname,
               COALESCE(lo.loanedBooks, 0) AS loanedBooks,
               ROUND(COALESCE(fi.total, 0), 2) AS totalFine
        FROM Members AS m
        LEFT JOIN (
            SELECT l.memberId, COUNT(*) - COUNT(r.loanId) AS loanedBooks
            FROM Loans AS l
            LEFT JOIN Returns AS r ON r.loanId = l.id
            GROUP BY l.memberId
        ) AS lo ON lo.memberId = m.id
        LEFT JOIN (
            SELECT f.memberId, SUM(f.amount) AS total
            FROM Fines AS f
            WHERE NOT EXISTS (
                SELECT 1 FROM PayedFines AS pf WHERE pf.fineId = f.id
            )
            GROUP BY f.memberId
        ) AS fi ON fi.memberId = m.id where m.id = ?;
        ";
        let members: Vec<Member> = conn.exec_map(
            stmt,
            (id,), // la virgule est obligatoire : tuple à un élément
            |(id, firstname, lastname,loaned_books_count,fine)| Member { id, firstname, lastname,fine,loaned_books_count},
        )?;

        return match members.get(0) {
            Some(m) => Ok(m.to_owned()),
            None => Err(Box::new(MissingError::new(id))),
        };
    }

    pub fn is_authorized_to_loan(&self) -> bool {
        return self.loaned_books_count < 5 && self.fine < 5.0;
    }
}