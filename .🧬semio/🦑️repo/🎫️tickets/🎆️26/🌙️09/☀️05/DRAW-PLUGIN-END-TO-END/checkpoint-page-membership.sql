CREATE TABLE IF NOT EXISTS hub_checkpoint_page_fact (
 space_id TEXT NOT NULL, document_id TEXT NOT NULL, checkpoint_id BLOB NOT NULL CHECK(length(checkpoint_id)=32),
 write_epoch INTEGER NOT NULL CHECK(write_epoch>0), ordinal INTEGER NOT NULL CHECK(ordinal>=0 AND ordinal<131072),
 digest BLOB NOT NULL CHECK(length(digest)=32), PRIMARY KEY(space_id,document_id,checkpoint_id,write_epoch,ordinal)
);
CREATE TABLE IF NOT EXISTS hub_checkpoint_page_seal (
 space_id TEXT NOT NULL, document_id TEXT NOT NULL, checkpoint_id BLOB NOT NULL CHECK(length(checkpoint_id)=32),
 write_epoch INTEGER NOT NULL CHECK(write_epoch>0), pages INTEGER NOT NULL CHECK(pages>=0 AND pages<=131072),
 PRIMARY KEY(space_id,document_id,checkpoint_id,write_epoch)
);
CREATE INDEX IF NOT EXISTS idx_checkpoint_page_digest ON hub_checkpoint_page_fact(space_id,document_id,checkpoint_id,write_epoch,digest);
