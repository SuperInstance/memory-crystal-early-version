use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::tile::TileId;

/// Lightweight metadata for indexing tiles in memory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileMeta {
    pub id: TileId,
    pub valence: f64,
    pub created: DateTime<Utc>,
    pub accessed: DateTime<Utc>,
    /// Lower-case words of the summary and the extracted values.
    pub words: HashSet<String>,
}

/// In-memory index for fast recall queries.
/// The lower-case words of `text`, the unit of keyword recall.
pub fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_matches('\'').to_lowercase())
        .filter(|w| !w.is_empty())
}

/// Saved as the list of its entries and rebuilt on load.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(from = "Vec<TileMeta>", into = "Vec<TileMeta>")]
pub struct CrystalIndex {
    tiles: HashMap<TileId, TileMeta>,
    by_valence: BTreeMap<OrderedValence, Vec<TileId>>,
    by_time: BTreeSet<(DateTime<Utc>, String)>,
    word_index: HashMap<String, HashSet<TileId>>,
}

/// Wrapper for f64 that implements Ord (BTreeMap requires it).
#[derive(Debug, Clone)]
struct OrderedValence(f64);

impl PartialEq for OrderedValence {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for OrderedValence {}

impl PartialOrd for OrderedValence {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrderedValence {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl From<Vec<TileMeta>> for CrystalIndex {
    fn from(entries: Vec<TileMeta>) -> Self {
        let mut index = Self::default();
        for meta in entries {
            index.insert(meta);
        }
        index
    }
}

impl From<CrystalIndex> for Vec<TileMeta> {
    fn from(index: CrystalIndex) -> Self {
        index.tiles.into_values().collect()
    }
}

impl CrystalIndex {
    /// Create a new empty index.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a tile into the index.
    /// Add an entry, replacing any with the same id.
    pub fn insert(&mut self, meta: TileMeta) {
        let id = meta.id.clone();
        self.remove(&id);
        self.by_valence
            .entry(OrderedValence(meta.valence))
            .or_default()
            .push(id.clone());
        self.by_time.insert((meta.created, id.0.clone()));
        for word in &meta.words {
            self.word_index
                .entry(word.clone())
                .or_default()
                .insert(id.clone());
        }
        self.tiles.insert(id, meta);
    }

    pub fn remove(&mut self, id: &TileId) -> Option<TileMeta> {
        let meta = self.tiles.remove(id)?;
        if let Some(ids) = self.by_valence.get_mut(&OrderedValence(meta.valence)) {
            ids.retain(|i| i != id);
            if ids.is_empty() {
                self.by_valence.remove(&OrderedValence(meta.valence));
            }
        }
        self.by_time.remove(&(meta.created, id.0.clone()));
        for word in &meta.words {
            if let Some(set) = self.word_index.get_mut(word) {
                set.remove(id);
                if set.is_empty() {
                    self.word_index.remove(word);
                }
            }
        }
        Some(meta)
    }

    /// Tiles holding any of the words in `query`, most distinct matches first,
    /// newest first among equals.
    pub fn query(&self, query: &[&str], limit: usize) -> Vec<TileId> {
        let wanted: HashSet<String> = query.iter().flat_map(|q| words(q)).collect();
        let mut matches: HashMap<&TileId, usize> = HashMap::new();
        for word in &wanted {
            for id in self.word_index.get(word).into_iter().flatten() {
                *matches.entry(id).or_default() += 1;
            }
        }
        let mut ranked: Vec<_> = matches.into_iter().collect();
        ranked.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| self.tiles[b.0].created.cmp(&self.tiles[a.0].created))
                .then_with(|| a.0 .0.cmp(&b.0 .0))
        });
        ranked
            .into_iter()
            .take(limit)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub fn top_by_valence(&self, limit: usize) -> Vec<TileId> {
        self.by_valence
            .iter()
            .rev() // Highest valence first.
            .flat_map(|(_, ids)| ids.iter().cloned())
            .take(limit)
            .collect()
    }

    /// Get most recent tiles.
    pub fn recent(&self, limit: usize) -> Vec<TileId> {
        self.by_time
            .iter()
            .rev() // Most recent first.
            .map(|(_, id)| TileId(id.clone()))
            .take(limit)
            .collect()
    }

    /// Get a tile's metadata.
    pub fn get(&self, id: &TileId) -> Option<&TileMeta> {
        self.tiles.get(id)
    }

    /// Total number of indexed tiles.
    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    /// Is the index empty?
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// Get all tile IDs.
    pub fn all_ids(&self) -> Vec<TileId> {
        self.tiles.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(valence: f64, words: &[&str]) -> TileMeta {
        TileMeta {
            id: TileId::new(),
            valence,
            created: Utc::now(),
            accessed: Utc::now(),
            words: words.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn insert_and_query() {
        let mut index = CrystalIndex::new();
        let m = meta(0.5, &["rust", "programming"]);
        let id = m.id.clone();
        index.insert(m);

        let results = index.query(&["rust"], 10);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0], id);
    }

    #[test]
    fn top_by_valence() {
        let mut index = CrystalIndex::new();
        let m1 = meta(0.3, &[]);
        let m2 = meta(0.9, &[]);
        let m3 = meta(0.6, &[]);
        let high_id = m2.id.clone();
        index.insert(m1);
        index.insert(m2);
        index.insert(m3);

        let top = index.top_by_valence(1);
        assert_eq!(top.len(), 1);
        assert_eq!(top[0], high_id);
    }

    #[test]
    fn recent() {
        let mut index = CrystalIndex::new();
        let mut m1 = meta(0.5, &[]);
        m1.created = Utc::now() - chrono::Duration::days(1);
        let m2 = meta(0.5, &[]);
        let recent_id = m2.id.clone();
        index.insert(m1);
        index.insert(m2);

        let recent = index.recent(1);
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0], recent_id);
    }

    #[test]
    fn remove_tile() {
        let mut index = CrystalIndex::new();
        let m = meta(0.5, &["test"]);
        let id = m.id.clone();
        index.insert(m);
        assert_eq!(index.len(), 1);

        index.remove(&id);
        assert!(index.is_empty());
        assert!(index.query(&["test"], 10).is_empty());
    }

    #[test]
    fn multi_constraint_query() {
        let mut index = CrystalIndex::new();
        let m1 = meta(0.5, &["rust", "systems"]);
        let m2 = meta(0.5, &["rust", "web"]);
        index.insert(m1);
        index.insert(m2);

        // Both match "rust", only one matches "systems".
        let results = index.query(&["rust"], 10);
        assert_eq!(results.len(), 2);

        let results = index.query(&["systems"], 10);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn empty_query() {
        let index = CrystalIndex::new();
        let results = index.query(&["nonexistent"], 10);
        assert!(results.is_empty());
    }
}
