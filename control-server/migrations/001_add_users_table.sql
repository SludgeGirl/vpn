create table if not exists users
(
    id          INTEGER PRIMARY KEY NOT NULL,
    user_key    TEXT,
    api_key     TEXT
);
