import ssl,socket,subprocess,sys,threading,os,pathlib
H=pathlib.Path("/private/tmp/claude-501/s/593184608116/scratchpad/nw")
if not (H/"k.pem").exists(): subprocess.run(["openssl","req","-x509","-newkey","rsa:2048","-nodes","-days","2","-subj","/CN=localhost","-keyout",str(H/"k.pem"),"-out",str(H/"c.pem")],check=True,capture_output=True)
for version in ("1.3","1.2"):
  for kind in ("clean","cut","reset"):
    x=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); x.load_cert_chain(H/"c.pem",H/"k.pem"); v=getattr(ssl.TLSVersion,"TLSv"+version.replace(".","_")); x.minimum_version=x.maximum_version=v
    l=socket.create_server(("127.0.0.1",0))
    def work():
        s,_=l.accept(); t=x.wrap_socket(s,server_side=True); t.recv(10); t.sendall(b"hello"); import time; time.sleep(.5)
        if kind=="clean":
            t.settimeout(1)
            try: t.unwrap()
            except Exception: pass
            t.close()
        else:
            import struct
            if kind=="reset": t.setsockopt(socket.SOL_SOCKET,socket.SO_LINGER,struct.pack("ii",1,0))
            socket.socket(fileno=t.detach()).close()
    th=threading.Thread(target=work,daemon=True); th.start(); print("=====",version,kind,flush=True); subprocess.run([str(H/"probe"),str(l.getsockname()[1])],timeout=10); l.close()
