.PHONY: db run build clean

db:
	sqlite3 todo.db "CREATE TABLE IF NOT EXISTS todo ( \
		id          TEXT PRIMARY KEY, \
		title       TEXT NOT NULL, \
		description TEXT, \
		status      TEXT NOT NULL DEFAULT 'Pending', \
		priority    TEXT NOT NULL DEFAULT 'Low', \
		created_at  DATETIME NOT NULL, \
		updated_at  DATETIME NOT NULL, \
		deleted     INTEGER NOT NULL DEFAULT 0 \
	);"
	@echo "✅ todo.db created with todo table"

run:
	cargo run

build:
	cargo build --release

clean:
	rm -f todo.db
	cargo clean
