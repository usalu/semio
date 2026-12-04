import {writeFileSync} from "node:fs";
writeFileSync(process.argv[2],JSON.stringify({args:process.argv.slice(3),pressure:process.env.SEMIO_CACHE_INODE_PRESSURE_V1,enabled:process.env.SEMIO_INODE_PRESSURE_DEVELOPMENT}));
