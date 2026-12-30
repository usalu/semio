const root="/Users/ueli/Documents/blocks.semio-tech.com";
Bun.serve({port:53911,async fetch(req){let path=decodeURIComponent(new URL(req.url).pathname);if(path.includes(".."))return new Response(null,{status:400});if(path.endsWith("/"))path+="index.html";const file=Bun.file(root+path);return await file.exists()?new Response(file):new Response(null,{status:404});}});
