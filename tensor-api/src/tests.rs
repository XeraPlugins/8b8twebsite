use super::*;

const TEST_DATA: &str = "test_data";

#[test]
fn test_parse_player_dat_mindcomplexity() {
    let dat_path = format!(
        "{}/0b0t/players/data/5b3a39be-24cc-3861-b90a-619502c73562.dat",
        TEST_DATA
    );
    let file = File::open(&dat_path).expect("Failed to open test .dat file");
    let mut decoder = GzDecoder::new(file);
    let mut data = Vec::new();
    decoder
        .read_to_end(&mut data)
        .expect("Failed to decompress");

    let player: PlayerDat = from_bytes(data.as_slice()).expect("Failed to parse NBT");
    let bukkit = player.bukkit_data.expect("Should have bukkit data");

    assert_eq!(bukkit.last_known_name, Some("MindComplexity".to_string()));
    assert_eq!(bukkit.first_played, Some(1773928561072));
    assert_eq!(bukkit.last_played, Some(1774211991033));

    if let Some(paper) = player.paper_data {
        assert_eq!(paper.last_seen, Some(1774211991033));
    }
}

#[test]
fn test_parse_player_dat_wqm() {
    let dat_path = format!(
        "{}/0b0t/players/data/dd9be595-03ac-32fc-bcd8-d3c3f272889c.dat",
        TEST_DATA
    );
    let file = File::open(&dat_path).expect("Failed to open test .dat file");
    let mut decoder = GzDecoder::new(file);
    let mut data = Vec::new();
    decoder
        .read_to_end(&mut data)
        .expect("Failed to decompress");

    let player: PlayerDat = from_bytes(data.as_slice()).expect("Failed to parse NBT");
    let bukkit = player.bukkit_data.expect("Should have bukkit data");

    assert_eq!(bukkit.last_known_name, Some("wqm".to_string()));
}

#[test]
fn test_parse_stats_json() {
    let json_path = format!(
        "{}/0b0t/players/stats/d4c3cd0f-2fff-419d-af3f-3c2dc5e01deb.json",
        TEST_DATA
    );
    let content = std::fs::read_to_string(&json_path).expect("Failed to read stats JSON");
    let stats: StatsJson = serde_json::from_str(&content).expect("Failed to parse JSON");

    let custom = &stats.stats.custom;
    let used = &stats.stats.used;
    let mined = &stats.stats.mined;

    assert_eq!(*custom.get("minecraft:play_time").unwrap_or(&0), 64328);
    assert_eq!(*custom.get("minecraft:deaths").unwrap_or(&0), 1);
    assert_eq!(*custom.get("minecraft:mob_kills").unwrap_or(&0), 2);
    assert_eq!(*used.get("minecraft:tnt").unwrap_or(&0), 13);
    assert_eq!(*used.get("minecraft:obsidian").unwrap_or(&0), 16);
    assert!(mined.is_empty());
}

#[test]
fn test_parse_stats_with_mined() {
    let json_path = format!(
        "{}/0b0t/players/stats/dd9be595-03ac-32fc-bcd8-d3c3f272889c.json",
        TEST_DATA
    );
    let content = std::fs::read_to_string(&json_path).expect("Failed to read stats JSON");
    let stats: StatsJson = serde_json::from_str(&content).expect("Failed to parse JSON");

    let mined = &stats.stats.mined;

    assert_eq!(*mined.get("minecraft:short_grass").unwrap_or(&0), 8);
    assert_eq!(*mined.get("minecraft:pink_petals").unwrap_or(&0), 3);
    assert_eq!(mined.values().sum::<i32>(), 11);
}

#[test]
fn test_skin_url_uses_name() {
    assert_eq!(
        get_skin_url("MindComplexity"),
        "https://mc-heads.net/avatar/MindComplexity"
    );
    assert_eq!(get_skin_url("wqm"), "https://mc-heads.net/avatar/wqm");
}

#[test]
fn test_resolve_player_info() {
    let (name, first, _, _) =
        resolve_player_info(TEST_DATA, "5b3a39be-24cc-3861-b90a-619502c73562");
    assert_eq!(name, "MindComplexity");
    assert!(first > 0);

    let (name, _, _, _) = resolve_player_info(TEST_DATA, "00000000-0000-0000-0000-000000000000");
    assert_eq!(name, "00000000-0000-0000-0000-000000000000");
}

#[test]
fn test_read_player_stats() {
    let stats = read_player_stats(TEST_DATA, "d4c3cd0f-2fff-419d-af3f-3c2dc5e01deb")
        .expect("Should parse stats");

    assert_eq!(stats.time_played, 64328);
    assert_eq!(stats.deaths, 1);
    assert_eq!(stats.kills, 0);
    assert_eq!(stats.mobs_killed, 2);
    assert_eq!(stats.tnt_used, 13);
    assert_eq!(stats.obsidian_placed, 16);
    assert_eq!(stats.blocks_broken, 0);
    assert_eq!(stats.netherite_mined, 0);
}

#[test]
fn test_read_player_stats_with_mined() {
    let stats = read_player_stats(TEST_DATA, "dd9be595-03ac-32fc-bcd8-d3c3f272889c")
        .expect("Should parse stats");

    assert_eq!(stats.blocks_broken, 11);
    assert_eq!(stats.deaths, 2);
}

#[tokio::test]
async fn test_import_refresh_errors_and_indexes() {
    let temp = std::env::temp_dir().join(format!(
        "tensor-api-test-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    let stats_dir = temp.join("0b0t/players/stats");
    let data_dir = temp.join("0b0t/players/data");
    std::fs::create_dir_all(&stats_dir).unwrap();
    std::fs::create_dir_all(&data_dir).unwrap();
    let uuid = "5b3a39be-24cc-3861-b90a-619502c73562";
    std::fs::write(stats_dir.join(format!("{uuid}.json")), r#"{"stats":{
        "minecraft:custom":{"minecraft:walk_one_cm":1500000000,"minecraft:sprint_one_cm":1000000000},
        "minecraft:mined":{"minecraft:stone":1500000000,"minecraft:dirt":1000000000},
        "minecraft:dropped":{"minecraft:stone":1500000000,"minecraft:dirt":1000000000}
    }}"#).unwrap();
    let db = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1)
        .connect("sqlite::memory:").await.unwrap();
    init_db(&db).await.unwrap();
    init_db(&db).await.unwrap();
    let state = AppState { db, server_path: temp.to_str().unwrap().to_string() };
    assert!(sync_single_player(&state, uuid).await);
    let (_, Json(result)) = get_player(State(state.clone()), axum::extract::Path(uuid.into())).await;
    let player = result.data.unwrap();
    assert_eq!(player.distance_travelled, 2_500_000_000);
    assert_eq!(player.blocks_broken, 2_500_000_000);
    assert_eq!(player.items_dropped, 2_500_000_000);
    assert_eq!(player.name, uuid);

    // Only metadata changes; the stats file remains byte-for-byte identical.
    std::fs::copy(format!("{TEST_DATA}/0b0t/players/data/{uuid}.dat"), data_dir.join(format!("{uuid}.dat"))).unwrap();
    assert!(sync_single_player(&state, uuid).await);
    let (status, Json(result)) = get_player(State(state.clone()), axum::extract::Path("mInDcOmPlExItY".into())).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(result.data.unwrap().name, "MindComplexity");
    let (_, Json(result)) = get_player(State(state.clone()), axum::extract::Path(uuid.into())).await;
    assert!(result.data.unwrap().last_seen > 0);

    let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(
        "EXPLAIN QUERY PLAN SELECT * FROM player_stats WHERE LOWER(name) = 'x' OR LOWER(uuid) = 'x'"
    ).fetch_all(&state.db).await.unwrap();
    assert!(plan.iter().any(|row| row.3.contains("USING INDEX")), "{plan:?}");
    assert!(!plan.iter().any(|row| row.3.contains("SCAN player_stats")), "{plan:?}");
    for column in ["kills", "deaths", "mobs_killed", "time_played", "blocks_broken", "tnt_used", "obsidian_mined", "netherite_mined"] {
        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(&format!(
            "EXPLAIN QUERY PLAN SELECT * FROM player_stats ORDER BY {column} DESC LIMIT 5"
        )).fetch_all(&state.db).await.unwrap();
        assert!(plan.iter().any(|row| row.3.contains("USING INDEX")), "{plan:?}");
        assert!(!plan.iter().any(|row| row.3.contains("TEMP B-TREE")), "{plan:?}");
    }
    let (status, _) = get_player(State(state.clone()), axum::extract::Path("MissingPlayer".into())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get_player(State(state.clone()), axum::extract::Path("../invalid".into())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    sqlx::query("DROP TABLE player_stats").execute(&state.db).await.unwrap();
    let (status, Json(result)) = get_player(State(state.clone()), axum::extract::Path(uuid.into())).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(result.error.as_deref(), Some("Database error"));
    state.db.close().await;
    std::fs::remove_dir_all(temp).unwrap();
}

#[tokio::test]
async fn test_populated_folders_arriving_after_startup() {
    let temp = std::env::temp_dir().join(format!(
        "tensor-api-folders-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    let players = temp.join("0b0t/players");
    std::fs::create_dir_all(&players).unwrap();
    let db = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1)
        .connect("sqlite::memory:").await.unwrap();
    init_db(&db).await.unwrap();
    let state = AppState { db, server_path: temp.to_str().unwrap().into() };
    assert!(sync_all_players(&state).await.starts_with("Error reading stats dir"));
    let staged = temp.join("staged");
    let uuid = "5b3a39be-24cc-3861-b90a-619502c73562";
    for (folder, extension) in [("stats", "json"), ("data", "dat")] {
        std::fs::create_dir(&staged).unwrap();
        std::fs::copy(format!("{TEST_DATA}/0b0t/players/{folder}/{uuid}.{extension}"),
            staged.join(format!("{uuid}.{extension}"))).unwrap();
        let destination = players.join(folder);
        std::fs::rename(&staged, &destination).unwrap();
        sync_changed_path(&state, &destination).await;
        let (status, Json(result)) = get_player(State(state.clone()), axum::extract::Path(uuid.into())).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(result.data.unwrap().name, if folder == "stats" { uuid } else { "MindComplexity" });
    }
    state.db.close().await;
    std::fs::remove_dir_all(temp).unwrap();
}
