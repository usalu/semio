/** 🗄️ Serves a snapshot of the published site on a private port: serve.ts <folder> <port> */
const { serveStaticSite } = await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { origin } = await serveStaticSite(process.argv[2]!, Number(process.argv[3]));
console.log(origin);
