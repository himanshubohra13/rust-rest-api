# 🦀 Rust Todo REST API

A lightweight REST API built with **Axum** and **SQLite**, written in Rust. Supports full CRUD operations on todos with status and priority tracking.

---

## Tech Stack

| Crate | Purpose |
|---|---|
| `axum 0.8` | HTTP framework |
| `tokio` | Async runtime |
| `sqlite` | Embedded database |
| `serde` / `serde_json` | JSON serialization |
| `chrono` | DateTime handling |
| `uuid` | ID generation |
| `strum` | Enum ↔ String conversion |

---

## Project Structure

```
src/
├── main.rs        # Router setup, server boot
├── db.rs          # All database queries
├── models.rs      # Structs and enums
└── routes.rs      # Route handlers
```

---

## Data Model

```json
{
  "id":          "uuid-v4",
  "title":       "string",
  "description": "string",
  "status":      "Pending | InProgress | Blocked | Completed",
  "priority":    "Low | Medium | High",
  "created_at":  "2025-01-15 10:30:00",
  "updated_at":  "2025-01-15 10:30:00",
  "deleted":     false
}
```

---

## API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/` | Health check |
| `GET` | `/todo/` | Get all todos |
| `POST` | `/todo/` | Create a todo |
| `GET` | `/todo/{id}` | Get a single todo |
| `PUT` | `/todo/{id}` | Replace a todo (all fields) |
| `PATCH` | `/todo/{id}` | Update a todo (partial fields) |
| `DELETE` | `/todo/{id}` | Delete a todo |

---

## Getting Started

### Prerequisites

- Rust (stable) — [install via rustup](https://rustup.rs)
- `sqlite3` CLI — comes pre-installed on macOS/Linux

### Setup & Run

```bash
git clone https://github.com/your-username/rust-rest-api.git
cd rust-rest-api

# 1. create the database
make db

# 2. start the server
make run
```

Server starts on `http://0.0.0.0:4000`

### Makefile Commands

| Command | Description |
|---|---|
| `make db` | Creates `todo.db` with the todo table |
| `make run` | Runs the server via `cargo run` |
| `make build` | Builds a release binary |
| `make clean` | Deletes `todo.db` and runs `cargo clean` |

### Database Schema

```sql
CREATE TABLE IF NOT EXISTS todo (
  id          TEXT PRIMARY KEY,
  title       TEXT NOT NULL,
  description TEXT,
  status      TEXT NOT NULL DEFAULT 'Pending',
  priority    TEXT NOT NULL DEFAULT 'Low',
  created_at  DATETIME NOT NULL,
  updated_at  DATETIME NOT NULL,
  deleted     INTEGER NOT NULL DEFAULT 0
);
```

---

## Example cURL Requests

### Create a todo
```bash
curl -X POST http://localhost:4000/todo/ \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Buy groceries",
    "description": "Milk, eggs, bread",
    "status": "Pending",
    "priority": "Medium"
  }'
```

### Get all todos
```bash
curl http://localhost:4000/todo/
```

### Get a single todo
```bash
curl http://localhost:4000/todo/<id>
```

### Update a todo (full replace)
```bash
curl -X PUT http://localhost:4000/todo/<id> \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Updated title",
    "description": "Updated description",
    "status": "InProgress",
    "priority": "High",
    "deleted": false
  }'
```

### Partial update (patch)
```bash
curl -X PATCH http://localhost:4000/todo/<id> \
  -H "Content-Type: application/json" \
  -d '{
    "status": "Completed"
  }'
```

### Delete a todo
```bash
curl -X DELETE http://localhost:4000/todo/<id>
```

---

## Response Format

### Success
```json
{
  "data": { ...todo object... }
}
```

### Error
```json
{
  "message": "something went wrong"
}
```

---

## Future Scope

### Pagination
Support `page` and `limit` query params on `GET /todo/`:
```
GET /todo/?page=1&limit=10
```
Response would include metadata:
```json
{
  "data": [...],
  "total": 100,
  "page": 1,
  "limit": 10
}
```

### Search & Filtering
Query params for filtering by field:
```
GET /todo/?status=Pending
GET /todo/?priority=High
GET /todo/?title=groceries
```

### Soft Delete
The `deleted` boolean column already exists in the schema. Currently deletes are hard deletes. Future work:
- `DELETE /todo/{id}` sets `deleted = true` instead of removing the row
- `GET /todo/` filters out deleted todos by default
- New endpoint `GET /todo/archived` returns soft-deleted todos

### Error Handling
Replace `unwrap()` calls with proper error propagation using a custom error type that implements `IntoResponse`, returning structured JSON errors with specific codes instead of generic 500s.

### Authentication
Add JWT-based auth middleware using `axum::middleware` — protect write endpoints (`POST`, `PUT`, `PATCH`, `DELETE`) while keeping `GET` public.

### Validation
Add the `validator` crate to `CreateTodo` and `PutTodo` structs:
- `title`: required, max 100 chars
- `description`: max 500 chars
- Return `400 Bad Request` with field-level error messages

### Migrations
Replace manual `CREATE TABLE` with a migration tool like `refinery` or `sqlx-migrate` to track schema changes across environments.

### Switch to `sqlx`
The current `sqlite` crate is low-level and requires manual binding. `sqlx` provides:
- Compile-time query verification
- Async-native queries
- Built-in connection pooling
- Migration support
