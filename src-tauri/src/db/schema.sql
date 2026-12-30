-- Money is stored as whole paisa (Rs. 1 = 100) to avoid rounding errors.
-- Timestamps are stored in UTC.
CREATE TABLE products (
    id          INTEGER PRIMARY KEY,
    name        TEXT    NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) > 0),
    price       INTEGER NOT NULL CHECK (price >= 0),
    owner_name  TEXT    NOT NULL CHECK (length(trim(owner_name)) > 0),
    created_at  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE orders (
    id                     INTEGER PRIMARY KEY,
    order_number           INTEGER NOT NULL UNIQUE CHECK (order_number > 0),
    product_id             INTEGER NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    product_name_snapshot  TEXT    NOT NULL,
    product_price_snapshot INTEGER NOT NULL CHECK (product_price_snapshot >= 0),
    owner_name_snapshot    TEXT    NOT NULL,
    count                  INTEGER NOT NULL CHECK (count > 0),
    total_sale             INTEGER NOT NULL,
    customer_name          TEXT,
    phone                  TEXT,
    address                TEXT,
    notes                  TEXT,
    status                 TEXT    NOT NULL DEFAULT 'PENDING',
    expense                INTEGER CHECK (expense >= 0),
    profit                 INTEGER,
    created_at             TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    delivered_at           TEXT,
    CHECK (total_sale = product_price_snapshot * count),
    CHECK (
        (status = 'PENDING'
            AND expense IS NULL AND profit IS NULL AND delivered_at IS NULL)
        OR
        (status = 'DELIVERED'
            AND expense IS NOT NULL AND profit IS NOT NULL AND delivered_at IS NOT NULL
            AND profit = total_sale - expense)
    )
);

CREATE INDEX idx_orders_status_created ON orders (status, created_at);
CREATE INDEX idx_orders_delivered ON orders (delivered_at);
