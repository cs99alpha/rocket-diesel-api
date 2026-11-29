# rocket-diesel-api

A small JSON REST API in Rust: [Rocket](https://rocket.rs) 0.5 for the web layer, [Diesel](https://diesel.rs) 2 for PostgreSQL access, with connection pooling through `rocket_sync_db_pools`.

It stores and fetches rows of a single `items` table. The goal was to get the full path working end to end (HTTP request → JSON → Diesel → Postgres → JSON response) and to learn how Rocket, Diesel migrations and async handlers fit together.

## Endpoints

| Method | Path | Body | Result |
|--------|------|------|--------|
| `GET`  | `/item/<uuid>` | none | `200` with the item as JSON, or `404` with `{"details": "..."}` |
| `POST` | `/` | `{"uuid": 1, "name": "widget", "number": 5}` | `201` with the created row, or an error body |

`uuid` is an integer primary key (the name is historical). `name` and `number` are optional.

## Schema

```sql
CREATE TABLE items (
  uuid INTEGER PRIMARY KEY,
  name VARCHAR,
  number INTEGER
);
```

It is created by the migration in `migrations/`.

## Run it

Requirements: Rust (stable), PostgreSQL, and the [Diesel CLI](https://diesel.rs/guides/getting-started) (`cargo install diesel_cli --no-default-features --features postgres`).

```bash
# 1. Configure the database (never commit the real .env)
cp .env.example .env        # then edit the username, password and database name

# 2. Create the database and run migrations
diesel setup
diesel migration run

# 3. Start the server (listens on http://127.0.0.1:8000 by default)
cargo run
```

Try it:

```bash
curl -X POST http://127.0.0.1:8000/ \
     -H 'Content-Type: application/json' \
     -d '{"uuid": 1, "name": "widget", "number": 5}'

curl http://127.0.0.1:8000/item/1
```

## Layout

```
src/main.rs      routes and Rocket setup
src/model.rs     Item (query) and NewItem (insert) structs
src/schema.rs    Diesel-generated schema
migrations/      SQL migrations (up/down)
Rocket.toml      pool size and timeout; the URL comes from the environment
front-end/       placeholder React app (see below)
```

## Status and known gaps

- `front-end/` is a stock Create React App with a single button. It is not wired to the API yet.
- No update/delete routes and no tests yet.
- `model.rs` uses the older `#[table_name = "..."]` attribute; newer Diesel versions prefer `#[diesel(table_name = items)]`.
