use libraryBorrow;

select id,firstname,lastname from Members where id = 1;

select b.id, b.title, b.description, a.alias as author from Books as b inner join libraryBorrow.Authors as a on b.authorId = a.id where b.id = 1;

select * from Loans;