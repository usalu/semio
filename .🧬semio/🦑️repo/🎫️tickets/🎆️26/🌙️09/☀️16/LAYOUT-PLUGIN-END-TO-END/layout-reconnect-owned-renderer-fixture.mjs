/** 🧪️ Emits controlled readiness and exit for the supervised listener check. */
if (process.env.RECONNECT_FIXTURE === "before") process.exit(1);
console.log("fixture ready");
if (process.env.RECONNECT_FIXTURE === "after") { await new Promise(resolve => setTimeout(resolve, 200)); process.exit(1); }
setInterval(() => {}, 1000);
