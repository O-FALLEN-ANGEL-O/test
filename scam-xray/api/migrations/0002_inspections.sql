-- Link investigations, kept only for the per-person daily limit. No links are stored.
CREATE TABLE inspections (
  reporter    TEXT NOT NULL,
  created_at  INTEGER NOT NULL
);
CREATE INDEX idx_inspections ON inspections(reporter, created_at);
