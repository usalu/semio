const {spawnSync}=require('node:child_process');
const path=require('node:path');
const dir=__dirname;
const python=path.join(dir,'🗑️generated','oracle-venv',process.platform==='win32'?'Scripts':'bin',process.platform==='win32'?'python.exe':'python');
const result=spawnSync(python,[path.join(dir,'cmap_reader_control.py')],{stdio:'inherit',env:{...process.env,PYTHONDONTWRITEBYTECODE:'1'}});
process.exit(result.status ?? 1);
