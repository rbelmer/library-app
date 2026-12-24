use libraryBorrow;

select id,firstname,lastname from Members where id = 1;

select b.id, b.title, b.description, a.alias as author from Books as b inner join libraryBorrow.Authors as a on b.authorId = a.id where b.id = 1;

select * from Loans;

select l.*
from Loans l
left join Returns r on r.loanId = l.id
where r.id is null
order by l.date;

SELECT m.*,
       COALESCE(lo.loanedBooks, 0) AS loanedBooks,
       CONCAT('€', ROUND(COALESCE(fi.total, 0), 2)) AS totalFine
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
) AS fi ON fi.memberId = m.id;SELECT m.*,
       COALESCE(lo.loanedBooks, 0) AS loanedBooks,
       CONCAT('€', ROUND(COALESCE(fi.total, 0), 2)) AS totalFine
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
) AS fi ON fi.memberId = m.id;