-- What players ask for, in their own words.
--
-- Separate from text_submissions on purpose. A passage is content that
-- reaches other players and needs moderation before it does. A suggestion
-- reaches nobody but the maintainer, so it needs no review queue and no
-- approval state - only a way to mark one as read.
CREATE TABLE suggestions (
    id TEXT PRIMARY KEY,
    -- NULL for a signed-out visitor. Feedback from somebody who has not made
    -- an account is still feedback, and requiring one loses most of it.
    user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
    body TEXT NOT NULL,
    -- Which screen the suggestion was sent from, so a report about "the
    -- buttons" can be placed without asking.
    page TEXT,
    handled BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_suggestions_handled ON suggestions(handled);
