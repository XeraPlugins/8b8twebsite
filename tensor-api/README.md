# Tensor API

8b8tTensor, stats API.

## Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Setup

```bash
cd tensor-api/
cargo build --release
```

## Run

```bash
# Folder of the Minecraft server that contains 0b0t/
# (default: /home/nate/SSDraid/volumes/164d1f8b-d2c5-4f99-84ab-7d3ccf914353)
export SERVER_PATH=/path/to/server
cargo run --release
```

Player stats are read from `$SERVER_PATH/0b0t/players/stats/`. Names and dates come from
`$SERVER_PATH/0b0t/players/data/`. The API watches both folders and refreshes a player when either
file changes. It waits for the `players` folder if missing, checking every 30 seconds.

Startup creates missing search and leaderboard indexes in the existing database. The first start
after upgrading can take longer while SQLite builds them. No database reset is needed.

Run the API tests with `cargo test --release --locked`. From the repository root, run the website
regression tests with `node --test tests/stats.test.cjs`.

## Endpoints

- `GET /player/:name` - Get player stats by name or UUID
- `GET /leaderboard?limit=10` - Get leaderboard (default 10 players)
