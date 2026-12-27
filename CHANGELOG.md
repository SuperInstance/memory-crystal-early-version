# Changelog

## 0.2.0

- `recall_collective` searches the words of stored memories (it matched internal
  key names, so it found nothing). Errors reading a tile are returned.
- Apostrophes no longer create quoted facts.
- Notes made in the same second are all kept in `recent`.
- No panic on long multi-byte text, or on very large ages in `forget` (which
  now forgets nothing for them).
- Stricter tile ids; atomic tile writes; `stats` sizes the tile files and lists
  unreadable ones.
- Valence outside 0..1 is an error; a summary stops growing at 8192 bytes.
- Breaking: `TileMeta::constraints` is now `words`; `CrystalStats` has `corrupt`.
