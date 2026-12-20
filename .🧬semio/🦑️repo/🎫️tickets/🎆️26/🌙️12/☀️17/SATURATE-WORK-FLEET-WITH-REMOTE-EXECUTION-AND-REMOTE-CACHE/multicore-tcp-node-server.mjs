import http from "node:http";
const ports=new Set();let requests=0;
const server=http.createServer((req,res)=>{ports.add(req.socket.remotePort);requests++;res.writeHead(404,{"content-type":"text/plain"});res.end("n\n");});
server.listen(Number(process.argv[2]),"127.0.0.1",1024);
setTimeout(()=>{console.log(JSON.stringify({requests,connections:ports.size}));process.exit(0);},Number(process.argv[3])*1000);
