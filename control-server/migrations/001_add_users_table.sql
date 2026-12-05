create table if not exists users
(
    id          INTEGER PRIMARY KEY NOT NULL,
    user_level  TEXT CHECK( user_level IN ('user', 'admin') ) NOT NULL,
    user_key    TEXT NOT NULL,
    api_key     TEXT NOT NULL
);

create unique index user_key_uniq on users(user_key);
create unique index api_key_uniq on users(api_key);
