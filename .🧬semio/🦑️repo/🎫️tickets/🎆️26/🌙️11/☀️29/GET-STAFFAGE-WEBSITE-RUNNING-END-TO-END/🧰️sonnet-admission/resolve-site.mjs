const from=process.argv.slice(2);
for(const base of from)for(const s of["vite","@vitejs/plugin-react","@tailwindcss/vite","tailwindcss","react","react-dom","esbuild","rollup"]){try{console.log("OK ",base.slice(-30),s,Bun.resolveSync(s,base).split("/.cache/b/")[1]?.slice(0,60)??Bun.resolveSync(s,base))}catch(e){console.log("ERR",base.slice(-30),s,String(e.message).slice(0,80))}}
