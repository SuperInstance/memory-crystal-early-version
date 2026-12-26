use memory_crystal::*;

fn store() -> (tempfile::TempDir, Crystal) {
    let dir = tempfile::tempdir().unwrap();
    let crystal = Crystal::open(dir.path()).unwrap();
    (dir, crystal)
}

#[test]
fn keyword_recall_finds_what_was_stored() {
    let (_dir, mut c) = store();
    c.crystallize("Alice fixed the pool bug.", SalienceMap::default())
        .unwrap();
    assert_eq!(c.recall_collective("alice", 5).unwrap().len(), 1);
}

#[test]
fn contractions_are_not_quotes() {
    let facts = ConstraintExtractor.extract("We don't think it's ready, said 'the boss'.");
    assert_eq!(facts.get("quoted").map(String::as_str), Some("the boss"));
}

#[test]
fn long_multibyte_text_does_not_panic() {
    let tile = TileEncoder::default().encode_with_valence(&"é".repeat(200), 0.5);
    let tiles = vec![&tile; 30];
    let decoder = TileDecoder {
        context_window: 399,
    };
    assert!(decoder.decode_collective(&tiles, "").content.len() <= 399);
}

#[test]
fn a_huge_age_forgets_nothing() {
    let (dir, mut c) = store();
    let id = c.crystallize("Keep me.", SalienceMap::default()).unwrap();
    let file = dir.path().join("tiles").join(format!("{id}.json"));
    let mut tile: Tile = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    tile.accessed_at -= chrono::Duration::days(3650);
    std::fs::write(&file, serde_json::to_string(&tile).unwrap()).unwrap();
    assert_eq!(c.forget(std::time::Duration::MAX).unwrap(), 0);
}

#[test]
fn stats_size_the_tiles() {
    let (dir, mut c) = store();
    for _ in 0..3 {
        c.crystallize(&"word ".repeat(90), SalienceMap::default())
            .unwrap();
    }
    let files: u64 = std::fs::read_dir(dir.path().join("tiles"))
        .unwrap()
        .map(|e| e.unwrap().metadata().unwrap().len())
        .sum();
    assert_eq!(c.stats().total_bytes, files);
}
