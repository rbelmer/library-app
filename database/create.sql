CREATE DATABASE IF NOT EXISTS libraryBorrow;

use libraryBorrow;

create table Members (
    id integer primary key unique auto_increment,
    firstname varchar(25) not null,
    lastname varchar(25) not null
);

create table Fines (
    id integer primary key unique auto_increment,
    memberId integer not null,
    foreign key (memberId) REFERENCES Members(id),
    amount float not null
);

create table Authors (
    id integer primary key unique auto_increment,
    firstname varchar(25),
    lastname  varchar(25),
    alias varchar(50) not null
);

create table Books (
    id  integer primary key unique auto_increment,
    title varchar(50) not null,
    description varchar(500),
    authorId integer not null,
    foreign key (authorId) references Authors(id)
);

create table Loans (
    id integer primary key unique auto_increment,
    date date not null,
    bookId integer not null,
    memberId integer not null,
    foreign key (bookId) references Books(id),
    foreign key (memberId) references Members(id)
);

insert into Fines (memberId, amount) values
(26, 1.17),
(3, 2.48),
(25, 6.27),
(11, 9.17),
(28, 1.35),
(12, 2.72),
(23, 7.25),
(5, 9.5),
(9, 3.81),
(2, 8.14),
(13, 2.38),
(21, 4.56),
(34, 3.4),
(30, 3.19),
(19, 8.4),
(36, 2.29),
(30, 1.35),
(32, 2.05),
(34, 5.56),
(14, 2.49);
