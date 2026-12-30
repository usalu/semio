from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import gzip, io, os
os.chdir('/Users/ueli/Documents/staffage.semio-tech.com')
class Handler(SimpleHTTPRequestHandler):
 def send_head(self):
  path=self.translate_path(self.path)
  if os.path.isdir(path): path=os.path.join(path,'index.html')
  try:
   data=open(path,'rb').read(); body=gzip.compress(data,mtime=0); self.send_response(200);self.send_header('Content-Type',self.guess_type(path));self.send_header('Content-Encoding','gzip');self.send_header('Content-Length',str(len(body)));self.end_headers();return io.BytesIO(body)
  except OSError:return super().send_head()
 def log_message(self,*args):pass
ThreadingHTTPServer(('127.0.0.1',18822),Handler).serve_forever()
