-- A deleted product that has orders is hidden, not removed.
ALTER TABLE products ADD COLUMN deleted_at TEXT;
