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
# Folder of the Minecraft server that contains 0b0t/ (default: ../../server, relative to where you run it)
export SERVER_PATH=/path/to/server
cargo run --release
```

Player stats are read from `$SERVER_PATH/0b0t/players/stats/`. On start-up the API prints the full
path it is using. If that folder doesn't exist it prints what to set, keeps serving the API, and starts
syncing as soon as the folder appears (checked every 30 seconds).

## Endpoints

- `GET /player/:name` - Get player stats by name or UUID
- `GET /leaderboard?limit=10` - Get leaderboard (default 10 players)
