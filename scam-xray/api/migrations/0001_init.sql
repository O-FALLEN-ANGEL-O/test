-- One row per report. No message text is ever stored: only fingerprints of
-- numbers, links and UPI IDs (SHA-256, made on the reporter's device) and a masked label.
CREATE TABLE reports (
  id          INTEGER PRIMARY KEY,
  created_at  INTEGER NOT NULL,          -- unix ms
  family      TEXT,                      -- scam family id from the engine, or NULL
  channel     TEXT NOT NULL,             -- sms | whatsapp | call | email | other
  reporter    TEXT NOT NULL              -- salted hash of the reporter IP
);
CREATE INDEX idx_reports_created ON reports(created_at);
CREATE INDEX idx_reports_reporter ON reports(reporter, created_at);

CREATE TABLE report_items (
  report_id   INTEGER NOT NULL REFERENCES reports(id) ON DELETE CASCADE,
  kind        TEXT NOT NULL,             -- phone | link | upi | email
  h           TEXT NOT NULL,             -- sha256 hex of "kind:key"
  masked      TEXT NOT NULL              -- e.g. +9198••••••10, bit.ly/…
);
CREATE INDEX idx_items_h ON report_items(h);
CREATE INDEX idx_items_report ON report_items(report_id);
