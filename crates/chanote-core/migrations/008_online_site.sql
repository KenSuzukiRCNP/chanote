-- v0.9.2: per-participant online flag and 拠点 (where the person was: a place, or free text).
--   * session.online stays: whether the user joined remotely (kept equal to the user's own
--     participant rows on save).
--   * Rows of a networked lesson can say which room (site) each participant was in;
--     usually left empty.
ALTER TABLE session_person ADD COLUMN online INTEGER NOT NULL DEFAULT 0;
ALTER TABLE session_person ADD COLUMN site_id TEXT;
ALTER TABLE session_person ADD COLUMN site_free TEXT;
ALTER TABLE temae_person ADD COLUMN online INTEGER NOT NULL DEFAULT 0;
ALTER TABLE temae_person ADD COLUMN site_id TEXT;
ALTER TABLE temae_person ADD COLUMN site_free TEXT;
