use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get},
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqliteConnectOptions, SqlitePool};
use std::str::FromStr;
use std::collections::HashMap;
use std::time::Duration;
use flate2::read::GzDecoder;
use std::fs::File;
use std::io::Read;
use fastnbt::from_bytes;
use notify::{RecommendedWatcher, RecursiveMode, Watcher, Event};

fn is_safe_path(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    if s.contains("..") || s.contains('/') || s.contains('\\') || s.contains('\0') {
        return false;
    }
    s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
    server_path: String,
}

#[derive(Debug, Deserialize)]
struct PlayerDat {
    #[serde(rename = "bukkit")]
    bukkit_data: Option<BukkitData>,
    #[serde(rename = "Paper")]
    paper_data: Option<PaperData>,
}

#[derive(Debug, Deserialize, Default)]
struct BukkitData {
    #[serde(rename = "firstPlayed", default)]
    first_played: Option<i64>,
    #[serde(rename = "lastPlayed", default)]
    last_played: Option<i64>,
    #[serde(rename = "lastKnownName", default)]
    last_known_name: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct PaperData {
    #[serde(rename = "LastSeen", default)]
    last_seen: Option<i64>,
}

fn read_player_dat(server_path: &str, uuid: &str) -> Option<(String, i64, i64, i64)> {
    if !is_safe_path(uuid) {
        return None;
    }
    let dat_path = format!("{}/0b0t/players/data/{}.dat", server_path, uuid);

    let file = match File::open(&dat_path) {
        Ok(f) => f,
        Err(_) => return None,
    };

    let mut decoder = GzDecoder::new(file);
    let mut data = Vec::new();
    if decoder.read_to_end(&mut data).is_err() {
        return None;
    }

    let player: Result<PlayerDat, _> = from_bytes(data.as_slice());

    match player {
        Ok(p) => {
            let name = p.bukkit_data.as_ref()
                .and_then(|b| b.last_known_name.clone())
                .unwrap_or_else(|| uuid.to_string());
            let first = p.bukkit_data.as_ref()
                .and_then(|b| b.first_played)
                .unwrap_or(0);
            let last = p.bukkit_data.as_ref()
                .and_then(|b| b.last_played)
                .unwrap_or(0);
            let last_seen = p.paper_data.as_ref()
                .and_then(|p| p.last_seen)
                .unwrap_or(last);
            Some((name, first, last, last_seen))
        }
        Err(_) => None,
    }
}

fn resolve_player_info(server_path: &str, uuid: &str) -> (String, i64, i64, i64) {
    if let Some((name, first, last, last_seen)) = read_player_dat(server_path, uuid) {
        return (name, first, last, last_seen);
    }

    (uuid.to_string(), 0, 0, 0)
}

#[derive(Debug, Deserialize)]
struct StatsJson {
    stats: StatsData,
}

#[derive(Debug, Deserialize, Default)]
struct StatsData {
    #[serde(rename = "minecraft:custom", default)]
    custom: HashMap<String, i32>,
    #[serde(rename = "minecraft:mined", default)]
    mined: HashMap<String, i32>,
    #[serde(rename = "minecraft:used", default)]
    used: HashMap<String, i32>,
    #[serde(rename = "minecraft:dropped", default)]
    dropped: HashMap<String, i32>,
}

struct PlayerStatsJson {
    time_played: i32,
    deaths: i32,
    kills: i32,
    mobs_killed: i32,
    distance_travelled: i64,
    tnt_used: i32,
    arrows_shot: i32,
    items_dropped: i64,
    elytra_used: i32,
    blocks_broken: i64,
    obsidian_mined: i32,
    obsidian_placed: i32,
    netherite_mined: i32,
    totems_used: i32,
}

fn read_player_stats(server_path: &str, uuid: &str) -> Option<PlayerStatsJson> {
    if !is_safe_path(uuid) {
        return None;
    }
    let stats_path = format!("{}/0b0t/players/stats/{}.json", server_path, uuid);
    let content = std::fs::read_to_string(&stats_path).ok()?;
    let stats: StatsJson = serde_json::from_str(&content).ok()?;

    let custom = &stats.stats.custom;
    let mined = &stats.stats.mined;
    let used = &stats.stats.used;
    let dropped = &stats.stats.dropped;

    Some(PlayerStatsJson {
        time_played: *custom.get("minecraft:play_time").unwrap_or(&0),
        deaths: *custom.get("minecraft:deaths").unwrap_or(&0),
        kills: *custom.get("minecraft:player_kills").unwrap_or(&0),
        mobs_killed: *custom.get("minecraft:mob_kills").unwrap_or(&0),
        distance_travelled: i64::from(*custom.get("minecraft:walk_one_cm").unwrap_or(&0))
            + i64::from(*custom.get("minecraft:sprint_one_cm").unwrap_or(&0))
            + i64::from(*custom.get("minecraft:fly_one_cm").unwrap_or(&0)),
        tnt_used: *used.get("minecraft:tnt").unwrap_or(&0),
        arrows_shot: *used.get("minecraft:bow").unwrap_or(&0),
        items_dropped: dropped.values().map(|&n| i64::from(n)).sum(),
        elytra_used: *used.get("minecraft:elytra").unwrap_or(&0),
        blocks_broken: mined.values().map(|&n| i64::from(n)).sum(),
        obsidian_mined: *mined.get("minecraft:obsidian").unwrap_or(&0),
        obsidian_placed: *used.get("minecraft:obsidian").unwrap_or(&0),
        netherite_mined: *mined.get("minecraft:netherite_block").unwrap_or(&0),
        totems_used: *used.get("minecraft:totem_of_undying").unwrap_or(&0),
    })
}

#[derive(sqlx::FromRow, Serialize, Clone)]
struct PlayerResponse {
    uuid: String,
    name: String,
    join_date: i64,
    last_seen: i64,
    deaths: i32,
    kills: i32,
    mobs_killed: i32,
    blocks_broken: i64,
    time_played: i32,
    tnt_used: i32,
    arrows_shot: i32,
    items_dropped: i64,
    distance_travelled: i64,
    obsidian_mined: i32,
    obsidian_placed: i32,
    netherite_mined: i32,
    elytra_used: i32,
    totems_used: i32,
    skin_url: String,
}

#[derive(Serialize)]
struct ApiResponse {
    success: bool,
    data: Option<PlayerResponse>,
    error: Option<String>,
}

async fn sync_single_player(state: &AppState, uuid: &str) -> bool {
    if !is_safe_path(uuid) {
        return false;
    }
    if let Some(stats) = read_player_stats(&state.server_path, uuid) {
        let (name, first_played, _last_played, last_seen) = resolve_player_info(&state.server_path, uuid);

        let result = sqlx::query(
            "INSERT INTO player_stats (uuid, name, join_date, last_seen, deaths, kills, mobs_killed, blocks_broken, time_played, tnt_used, arrows_shot, items_dropped, distance_travelled, obsidian_mined, obsidian_placed, netherite_mined, elytra_used, totems_used, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP)
             ON CONFLICT(uuid) DO UPDATE SET
                name = excluded.name,
                join_date = excluded.join_date,
                last_seen = excluded.last_seen,
                deaths = excluded.deaths,
                kills = excluded.kills,
                mobs_killed = excluded.mobs_killed,
                blocks_broken = excluded.blocks_broken,
                time_played = excluded.time_played,
                tnt_used = excluded.tnt_used,
                arrows_shot = excluded.arrows_shot,
                items_dropped = excluded.items_dropped,
                distance_travelled = excluded.distance_travelled,
                obsidian_mined = excluded.obsidian_mined,
                obsidian_placed = excluded.obsidian_placed,
                netherite_mined = excluded.netherite_mined,
                elytra_used = excluded.elytra_used,
                totems_used = excluded.totems_used,
                updated_at = CURRENT_TIMESTAMP"
        )
        .bind(uuid)
        .bind(&name)
        .bind(first_played)
        .bind(last_seen)
        .bind(stats.deaths)
        .bind(stats.kills)
        .bind(stats.mobs_killed)
        .bind(stats.blocks_broken)
        .bind(stats.time_played)
        .bind(stats.tnt_used)
        .bind(stats.arrows_shot)
        .bind(stats.items_dropped)
        .bind(stats.distance_travelled)
        .bind(stats.obsidian_mined)
        .bind(stats.obsidian_placed)
        .bind(stats.netherite_mined)
        .bind(stats.elytra_used)
        .bind(stats.totems_used)
        .execute(&state.db)
        .await;

        match result {
            Ok(_) => return true,
            Err(error) => eprintln!("Could not sync player {uuid}: {error}"),
        }
    }
    false
}

async fn sync_all_players(state: &AppState) -> String {
    let stats_dir = format!("{}/0b0t/players/stats/", state.server_path);
    let entries = match std::fs::read_dir(&stats_dir) {
        Ok(entries) => entries,
        Err(error) => return format!("Error reading stats dir: {error}"),
    };
    let mut synced = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Some(uuid) = path.file_stem().and_then(|s| s.to_str()) {
                if sync_single_player(state, uuid).await {
                    synced += 1;
                }
            }
        }
    }
    format!("Synced {synced} players")
}

async fn sync_changed_path(state: &AppState, path: &std::path::Path) {
    let name = path.file_name().and_then(|s| s.to_str());
    if path.is_dir() && matches!(name, Some("stats" | "data")) {
        println!("Player folder changed: {}", sync_all_players(state).await);
        return;
    }
    let extension = path.extension().and_then(|s| s.to_str());
    let folder = path.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str());
    if matches!((folder, extension), (Some("stats"), Some("json")) | (Some("data"), Some("dat"))) {
        if let Some(uuid) = path.file_stem().and_then(|s| s.to_str()) {
            sync_single_player(state, uuid).await;
        }
    }
}

#[derive(sqlx::FromRow, Serialize, Clone)]
struct PlayerQuery {
    uuid: String,
    name: String,
    join_date: i64,
    last_seen: i64,
    deaths: i32,
    kills: i32,
    mobs_killed: i32,
    blocks_broken: i64,
    time_played: i32,
    tnt_used: i32,
    arrows_shot: i32,
    items_dropped: i64,
    distance_travelled: i64,
    obsidian_mined: i32,
    obsidian_placed: i32,
    netherite_mined: i32,
    elytra_used: i32,
    totems_used: i32,
}

fn get_skin_url(name: &str) -> String {
    format!("https://mc-heads.net/avatar/{}", name)
}

async fn get_player(
    State(state): State<AppState>,
    axum::extract::Path(name): axum::extract::Path<String>,
) -> (StatusCode, Json<ApiResponse>) {
    if !is_safe_path(&name) {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse {
            success: false,
            data: None,
            error: Some("Invalid player name or UUID format".to_string()),
        }));
    }

    let search_key = name.to_lowercase();

    let result = sqlx::query_as::<_, PlayerQuery>(
         "SELECT uuid, name, join_date, last_seen, deaths, kills, mobs_killed, blocks_broken, time_played, tnt_used, arrows_shot, items_dropped, distance_travelled, obsidian_mined, obsidian_placed, netherite_mined, elytra_used, totems_used
         FROM player_stats WHERE LOWER(name) = ? OR LOWER(uuid) = ?"
    )
    .bind(&search_key)
    .bind(&search_key)
    .fetch_optional(&state.db)
    .await;

    match result {
        Ok(Some(player)) => {
            let response = PlayerResponse {
                uuid: player.uuid.clone(),
                name: player.name.clone(),
                join_date: player.join_date,
                last_seen: player.last_seen,
                deaths: player.deaths,
                kills: player.kills,
                mobs_killed: player.mobs_killed,
                blocks_broken: player.blocks_broken,
                time_played: player.time_played,
                tnt_used: player.tnt_used,
                arrows_shot: player.arrows_shot,
                items_dropped: player.items_dropped,
                distance_travelled: player.distance_travelled,
                obsidian_mined: player.obsidian_mined,
                obsidian_placed: player.obsidian_placed,
                netherite_mined: player.netherite_mined,
                elytra_used: player.elytra_used,
                totems_used: player.totems_used,
                skin_url: get_skin_url(&player.name),
            };

            (StatusCode::OK, Json(ApiResponse {
                success: true,
                data: Some(response),
                error: None,
            }))
        }
        Ok(None) => {
            (StatusCode::NOT_FOUND, Json(ApiResponse {
                success: false,
                data: None,
                error: Some("Player not found".to_string()),
            }))
        }
        Err(error) => {
            eprintln!("Player lookup failed: {error}");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse {
                success: false,
                data: None,
                error: Some("Database error".to_string()),
            }))
        }
    }
}

#[derive(Serialize)]
struct LeaderboardEntry {
    uuid: String,
    name: String,
    join_date: i64,
    last_seen: i64,
    deaths: i32,
    kills: i32,
    mobs_killed: i32,
    time_played: i32,
    blocks_broken: i64,
    tnt_used: i32,
    obsidian_mined: i32,
    netherite_mined: i32,
    elytra_used: i32,
    totems_used: i32,
    arrows_shot: i32,
    distance_travelled: i64,
    skin_url: String,
}

async fn get_leaderboard(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> (StatusCode, Json<serde_json::Value>) {
    let limit = params.get("limit").and_then(|l| l.parse().ok()).unwrap_or(10).clamp(1, 100);
    let sort = params.get("sort").map(|s| s.as_str()).unwrap_or("kills");

    let order_column = match sort {
        "deaths" => "deaths",
        "mobs_killed" => "mobs_killed",
        "time_played" => "time_played",
        "blocks_broken" => "blocks_broken",
        "tnt_used" => "tnt_used",
        "obsidian_mined" => "obsidian_mined",
        "obsidian_placed" => "obsidian_placed",
        "netherite_mined" => "netherite_mined",
        "elytra_used" => "elytra_used",
        "totems_used" => "totems_used",
        "arrows_shot" => "arrows_shot",
        "distance_travelled" => "distance_travelled",
        "last_seen" => "last_seen",
        _ => "kills",
    };

    let query = format!(
         "SELECT uuid, name, join_date, last_seen, deaths, kills, mobs_killed, blocks_broken, time_played, tnt_used, arrows_shot, items_dropped, distance_travelled, obsidian_mined, obsidian_placed, netherite_mined, elytra_used, totems_used
         FROM player_stats ORDER BY {} DESC LIMIT ?",
         order_column
    );

    let result = sqlx::query_as::<_, PlayerQuery>(&query)
    .bind(limit)
    .fetch_all(&state.db)
    .await;

    match result {
        Ok(players) => {
            let entries: Vec<LeaderboardEntry> = players.into_iter().map(|p| {
                LeaderboardEntry {
                    uuid: p.uuid,
                    name: p.name.clone(),
                    join_date: p.join_date,
                    last_seen: p.last_seen,
                    deaths: p.deaths,
                    kills: p.kills,
                    mobs_killed: p.mobs_killed,
                    time_played: p.time_played,
                    blocks_broken: p.blocks_broken,
                    tnt_used: p.tnt_used,
                    obsidian_mined: p.obsidian_mined,
                    netherite_mined: p.netherite_mined,
                    elytra_used: p.elytra_used,
                    totems_used: p.totems_used,
                    arrows_shot: p.arrows_shot,
                    distance_travelled: p.distance_travelled,
                    skin_url: get_skin_url(&p.name),
                }
            }).collect();

            (StatusCode::OK, Json(serde_json::json!({
                "success": true,
                "data": entries
            })))
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
            "success": false,
            "error": "Database error"
        }))),
    }
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "version": "1.1.0",
        "endpoints": {
            "GET /player/:name": "Get player stats by name or UUID",
            "GET /leaderboard": "Get leaderboard (params: sort, limit)",
            "GET /health": "Health check"
        }
    }))
}

async fn init_db(db: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS player_stats (
            uuid TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            join_date INTEGER NOT NULL,
            last_seen INTEGER DEFAULT 0,
            deaths INTEGER DEFAULT 0,
            kills INTEGER DEFAULT 0,
            mobs_killed INTEGER DEFAULT 0,
            blocks_broken INTEGER DEFAULT 0,
            time_played INTEGER DEFAULT 0,
            tnt_used INTEGER DEFAULT 0,
            arrows_shot INTEGER DEFAULT 0,
            items_dropped INTEGER DEFAULT 0,
            distance_travelled INTEGER DEFAULT 0,
            obsidian_mined INTEGER DEFAULT 0,
            obsidian_placed INTEGER DEFAULT 0,
            netherite_mined INTEGER DEFAULT 0,
            elytra_used INTEGER DEFAULT 0,
            totems_used INTEGER DEFAULT 0,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )"
    )
    .execute(db)
    .await?;

    for column in ["LOWER(name)", "LOWER(uuid)", "kills", "deaths", "mobs_killed",
        "time_played", "blocks_broken", "tnt_used", "obsidian_mined", "netherite_mined"] {
        let index = column.replace(['(', ')'], "_");
        sqlx::query(&format!("CREATE INDEX IF NOT EXISTS player_stats_{index} ON player_stats ({column})"))
            .execute(db).await?;
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    // The 8b8t server folder (contains 0b0t/). SERVER_PATH overrides it.
    let server_path = std::env::var("SERVER_PATH")
        .unwrap_or_else(|_| "/home/nate/SSDraid/volumes/164d1f8b-d2c5-4f99-84ab-7d3ccf914353".to_string());

    let cwd = std::env::current_dir().expect("Failed to get current directory");
    let db_path = cwd.join("tensor.db");

    let db_url = format!("sqlite://{}", db_path.display());
    let options = SqliteConnectOptions::from_str(&db_url)
        .expect("Failed to parse DB URL")
        .create_if_missing(true);
    let db = SqlitePool::connect_with(options).await.unwrap();

    init_db(&db).await.expect("Failed to initialize player database");

    // Player stats are read from $SERVER_PATH/0b0t/players/stats/. Say exactly where, and what to set if it's
    // missing, instead of failing with a bare "No such file or directory".
    let stats_dir = format!("{}/0b0t/players/stats/", server_path);
    let stats_dir_shown = std::path::Path::new(&stats_dir)
        .canonicalize()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| cwd.join(&stats_dir).display().to_string());
    println!("Reading player stats from {}", stats_dir_shown);
    if !std::path::Path::new(&stats_dir).is_dir() {
        eprintln!(
            "Player stats folder not found: {}\n\
             Set SERVER_PATH to the Minecraft server folder that contains 0b0t/ (currently \"{}\").\n\
             The API keeps running and starts syncing as soon as the folder exists.",
            stats_dir_shown, server_path
        );
    }

    let state = AppState {
        db,
        server_path: server_path.clone(),
    };

    let state_clone = state.clone();
    let watch_dir = format!("{}/0b0t/players", server_path);
    std::thread::spawn(move || {
        // Watch the parent so metadata and newly created stats folders are included.
        while !std::path::Path::new(&watch_dir).is_dir() {
            std::thread::sleep(Duration::from_secs(30));
        }
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let (tx, mut rx) = tokio::sync::mpsc::channel(100);

            let watcher = RecommendedWatcher::new(
                move |res: Result<Event, notify::Error>| {
                    if let Ok(event) = res {
                        if event.kind.is_modify() || event.kind.is_create() {
                            for path in event.paths {
                                let _ = tx.blocking_send(path);
                            }
                        }
                    }
                },
                notify::Config::default(),
            );
            let mut watcher = match watcher {
                Ok(watcher) => watcher,
                Err(e) => {
                    eprintln!("Could not start the player stats watcher: {}", e);
                    println!("Startup sync complete: {}", sync_all_players(&state_clone).await);
                    return;
                }
            };
            if let Err(e) = watcher.watch(std::path::Path::new(&watch_dir), RecursiveMode::Recursive) {
                eprintln!("Could not watch {}: {}", watch_dir, e);
                println!("Startup sync complete: {}", sync_all_players(&state_clone).await);
                return;
            }
            println!("Watching {} for player changes", watch_dir);
            println!("Startup sync complete: {}", sync_all_players(&state_clone).await);

            while let Some(path) = rx.recv().await {
                sync_changed_path(&state_clone, &path).await;
            }
        });
    });

    let cors = tower_http::cors::CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any);

    let app = Router::new()
        .route("/player/:name", get(get_player))
        .route("/leaderboard", get(get_leaderboard))
        .route("/health", get(health))
        .layer(cors)
        .with_state(state);

    println!("Server listening on 0.0.0.0:7002");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:7002").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests;
