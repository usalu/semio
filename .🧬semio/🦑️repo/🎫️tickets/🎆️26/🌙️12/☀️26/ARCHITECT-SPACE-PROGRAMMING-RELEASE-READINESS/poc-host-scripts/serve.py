"""🛰️ Static localhost server for a proof site: `python3 -I serve.py <site> <port>`."""
import functools,http.server,sys
class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map={**http.server.SimpleHTTPRequestHandler.extensions_map,".js":"text/javascript",".mjs":"text/javascript",".wasm":"application/wasm",".svg":"image/svg+xml",".json":"application/json"}
http.server.ThreadingHTTPServer(("127.0.0.1",int(sys.argv[2])),functools.partial(Handler,directory=sys.argv[1])).serve_forever()
