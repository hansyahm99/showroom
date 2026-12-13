create table cars (
    id serial primary key,
    brand text not null,
    model text not null,
    year INT NOT NULL,
    price bigint not null,
    sold boolean not null default FALSE
);

insert into cars (brand, model, year, price)
values ('Toyota', 'Avanza', 2025, 21000000),
        ('Honda', 'Brio', 2021, 150000000);