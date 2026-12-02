-- v0.8: 炉の切り方 (with 勝手 → 八炉) and a mark on attachments (e.g. 茶会記).
ALTER TABLE temae ADD COLUMN ro_kiri TEXT;   -- yojohan | sumiro | mukogiri | daimegiri | '?'
-- earlier 炉 records: the usual cut (四畳半切)
UPDATE temae SET ro_kiri = 'yojohan' WHERE hearth IN ('ro', 'tsurigama', 'sukigi') AND ro_kiri IS NULL;
ALTER TABLE attachment ADD COLUMN tag TEXT;  -- chakaiki | NULL
