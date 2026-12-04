import {Database} from "bun:sqlite";
const db=new Database(process.argv[2]!,{readonly:true});
try{console.log(JSON.stringify({row:db.query("SELECT typeof(bytes) AS kind, hex(bytes) AS bytes, length(bytes) AS length, sealed FROM wal_segment WHERE document=? AND segment_index=?").get(process.argv[3]!,Number(process.argv[4] ?? 0)),integrity:db.query("PRAGMA integrity_check").get()}));}finally{db.close();}
