PRAGMA foreign_keys=ON;

CREATE TABLE attachment_body (
    id INTEGER PRIMARY KEY,
    byte_count INTEGER NOT NULL CHECK (typeof(byte_count)='integer' AND byte_count>=0),
    sealed INTEGER NOT NULL DEFAULT 0 CHECK (sealed IN (0,1,2))
);

CREATE TABLE attachment_body_page (
    body_id INTEGER NOT NULL REFERENCES attachment_body(id),
    ordinal INTEGER NOT NULL CHECK (typeof(ordinal)='integer' AND ordinal>=0),
    data BLOB NOT NULL CHECK (typeof(data)='blob' AND length(data) BETWEEN 1 AND 4096),
    PRIMARY KEY (body_id, ordinal)
) WITHOUT ROWID;

CREATE TABLE attachment_body_use (
    kind TEXT NOT NULL CHECK (kind IN ('file','role')),
    owner_id INTEGER NOT NULL CHECK (owner_id>0),
    body_id INTEGER NOT NULL REFERENCES attachment_body(id),
    PRIMARY KEY (kind, owner_id)
) WITHOUT ROWID;

CREATE INDEX attachment_body_use_body ON attachment_body_use(body_id);

CREATE TRIGGER attachment_body_begin BEFORE INSERT ON attachment_body WHEN NEW.sealed<>0
BEGIN SELECT RAISE(ABORT,'body must begin unpublished'); END;

CREATE TRIGGER attachment_body_page_append BEFORE INSERT ON attachment_body_page
WHEN NOT EXISTS (
    SELECT 1 FROM attachment_body AS body WHERE body.id=NEW.body_id AND body.sealed=0
        AND NEW.ordinal < (body.byte_count / 4096) + (body.byte_count % 4096 <> 0)
        AND length(NEW.data)=min(4096,body.byte_count-4096*NEW.ordinal)
)
BEGIN SELECT RAISE(ABORT,'page does not match pending body'); END;

CREATE TRIGGER attachment_body_page_immutable BEFORE UPDATE ON attachment_body_page
BEGIN SELECT RAISE(ABORT,'page is immutable'); END;

CREATE TRIGGER attachment_body_page_remove BEFORE DELETE ON attachment_body_page
WHEN EXISTS (SELECT 1 FROM attachment_body WHERE id=OLD.body_id AND sealed=1)
BEGIN SELECT RAISE(ABORT,'sealed body page is immutable'); END;

CREATE TRIGGER attachment_body_seal BEFORE UPDATE ON attachment_body
WHEN NEW.id<>OLD.id OR NEW.byte_count<>OLD.byte_count OR NOT (
    (OLD.sealed=0 AND NEW.sealed=1 AND
        (SELECT count(*) FROM attachment_body_page WHERE body_id=OLD.id) =
        (OLD.byte_count / 4096) + (OLD.byte_count % 4096 <> 0))
    OR (OLD.sealed IN (0,1) AND NEW.sealed=2 AND
        NOT EXISTS (SELECT 1 FROM attachment_body_use WHERE body_id=OLD.id))
)
BEGIN SELECT RAISE(ABORT,'invalid attachment body transition'); END;

CREATE TRIGGER attachment_body_remove BEFORE DELETE ON attachment_body WHEN OLD.sealed<>2
BEGIN SELECT RAISE(ABORT,'body must enter retirement before removal'); END;

CREATE TRIGGER attachment_body_use_sealed BEFORE INSERT ON attachment_body_use
WHEN NOT EXISTS (SELECT 1 FROM attachment_body WHERE id=NEW.body_id AND sealed=1)
BEGIN SELECT RAISE(ABORT,'attachment body must be sealed before use'); END;

CREATE TRIGGER attachment_body_use_immutable BEFORE UPDATE ON attachment_body_use
BEGIN SELECT RAISE(ABORT,'attachment body use is immutable'); END;
