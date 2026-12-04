-- v0.9: who did what, per temae row.
--   * Every participant of a row is a temae_person row — including the user (the "self"
--     person) and the host (role 'teishu'). temae.host_id / host_free / my_role / my_seat /
--     my_role_note stay as caches derived from them on save (stats and filters read them).
--   * 役 (yaku): tags on a participant — kinin (貴人), kiyotsugu (清次), shokyaku (正客),
--     tsume (詰) or free text (月, 花, 東 …). JSON array. is_last stays as a cache of 'tsume'.
--   * 内訳 (temae_part): the procedures done inside a row (a 七事式): which procedure, who
--     did it, how many times. by_me caches whether that was the user.
--   * The 貴人 axis of a row is dropped (貴人点・貴人清次 are procedures since v0.8; inside a
--     七事式 it is a 付物, and who sat as 貴人 is a 役).
--   * Session rosters keep roles only for 茶事・茶会 (inherited by rows without participants
--     of their own); for lessons they are a list of who was there (role 'member').
-- Existing records are converted by Rust code on first start (session.format < 2).
ALTER TABLE session ADD COLUMN format INTEGER NOT NULL DEFAULT 0;
ALTER TABLE session_person ADD COLUMN yaku TEXT;
ALTER TABLE temae_person ADD COLUMN yaku TEXT;
ALTER TABLE temae ADD COLUMN my_yaku TEXT;
ALTER TABLE temae DROP COLUMN kinin;

CREATE TABLE temae_part (
  id             INTEGER PRIMARY KEY,
  temae_id       INTEGER NOT NULL REFERENCES temae(id) ON DELETE CASCADE,
  ord            INTEGER NOT NULL,
  part_temae_id  TEXT,          -- main procedure (vocab id)
  part_alias_id  TEXT,          -- the name chosen, when it is an alias
  part_free      TEXT,
  person_id      TEXT,          -- who did it
  name_free      TEXT,
  by_role        TEXT,          -- or only which role did it (teishu | hanto | …)
  count          INTEGER NOT NULL DEFAULT 1,
  note           TEXT,
  by_me          INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX temae_part_t ON temae_part(temae_id);

DROP VIEW IF EXISTS temae_person_eff;
CREATE VIEW temae_person_eff AS
  SELECT tp.temae_id, tp.person_id, tp.name_free, tp.role, tp.seat, tp.is_last, tp.role_note, tp.yaku, 0 AS inherited
    FROM temae_person tp
  UNION ALL
  SELECT t.id, sp.person_id, sp.name_free,
         CASE sp.role WHEN 'guest' THEN 'kyaku' WHEN 'host' THEN 'teishu' ELSE sp.role END,
         sp.seat, sp.is_last, sp.role_note, sp.yaku, 1
    FROM temae t
    JOIN session s ON s.id = t.session_id
    JOIN session_person sp ON sp.session_id = t.session_id
   WHERE s.form IN ('chaji', 'chakai')
     AND sp.role IN ('host', 'guest', 'hanto', 'mizuya', 'kengaku')
     AND NOT EXISTS (SELECT 1 FROM temae_person x WHERE x.temae_id = t.id);
