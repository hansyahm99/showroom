CREATE TABLE sesseions (
    token TEXT PRIMARY KEY,
    users_id INT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL
);