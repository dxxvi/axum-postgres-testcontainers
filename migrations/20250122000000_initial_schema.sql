-- Create PERSON table
create table PERSON (
    ID uuid default uuidv7() primary key,
    NAME varchar(99) not null,
    SPECIAL_DATETIME timestamp,
    MALE boolean,
    PURCHASE_COUNT smallint default 0
);

-- Create BOOK table
create table BOOK (
    ID uuid default uuidv7() primary key,
    TITLE varchar(99) not null,
    PRICE numeric(9, 2)
);

-- Create PURCHASE table
create table PURCHASE (
    DATE_TIME timestamp default LOCALTIMESTAMP,
    PERSON_ID uuid           not null,
    BOOK_ID   uuid           not null,
    VOLUME    integer        not null,
    AMOUNT    numeric(99, 2) not null,
    constraint PURCHASE_PK primary key (DATE_TIME, PERSON_ID, BOOK_ID)
);

-- Add foreign key constraints
alter table PURCHASE
    add constraint PURCHASE_FK_1 foreign key (BOOK_ID) references BOOK;
alter table PURCHASE
    add constraint PURCHASE_FK_2 foreign key (PERSON_ID) references PERSON;