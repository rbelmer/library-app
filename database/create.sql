CREATE DATABASE IF NOT EXISTS libraryBorrow;

use libraryBorrow;

drop table Loans;
drop table Books;
drop table Authors;
drop table Fines;
drop table Members;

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
    date DATE DEFAULT (DATE_FORMAT(NOW(), '%Y-%m-%d')),
    bookId integer not null,
    memberId integer not null,
    foreign key (bookId) references Books(id),
    foreign key (memberId) references Members(id)
);