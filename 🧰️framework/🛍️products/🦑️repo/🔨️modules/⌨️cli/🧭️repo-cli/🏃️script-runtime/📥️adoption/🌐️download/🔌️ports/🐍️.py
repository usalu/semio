import ssl
import sys
import urllib.error
import urllib.parse
import urllib.request

class SingleRequest(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None

url, local = sys.argv[1:]
context = ssl.create_default_context()
if hasattr(ssl, "TLSVersion"):
    context.minimum_version = ssl.TLSVersion.TLSv1_2
handlers = [SingleRequest(), urllib.request.HTTPSHandler(context=context)]
if local == "1":
    handlers.append(urllib.request.ProxyHandler({}))
opener = urllib.request.build_opener(*handlers)
try:
    response = opener.open(url, timeout=30)
except urllib.error.HTTPError as error:
    response = error
with response:
    status = response.getcode()
    redirect = response.headers.get("Location", "")
    if status == 200:
        while True:
            chunk = response.read(65536)
            if not chunk:
                break
            sys.stdout.buffer.write(chunk)
    print("@repo-runtime:" + str(status), file=sys.stderr)
    print(urllib.parse.urljoin(url, redirect) if redirect else "", file=sys.stderr)
