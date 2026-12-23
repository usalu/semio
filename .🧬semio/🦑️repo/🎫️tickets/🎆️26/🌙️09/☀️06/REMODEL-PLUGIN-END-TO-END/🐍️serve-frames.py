"""🎞️ Serves one folder of test frames on 127.0.0.1 with CORS for the local playground. Usage: python3 <this file> <folder> <port>"""
import http.server
import os
import sys


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Access-Control-Allow-Origin", "http://127.0.0.1:60345")
        self.send_header("Cross-Origin-Resource-Policy", "cross-origin")
        super().end_headers()


os.chdir(sys.argv[1])
http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[2])), Handler).serve_forever()
