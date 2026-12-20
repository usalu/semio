import os, ssl, subprocess, pathlib, urllib.request, json, sys, tempfile
out=pathlib.Path(__file__).parent/'🗑️generated'
home=pathlib.Path(tempfile.mkdtemp(dir=out))
key=home/'key.pem'
cert=home/'cert.pem'
conf=home/'test.cnf'
conf.write_text('[req]\ndistinguished_name=names\nx509_extensions=ext\nprompt=no\n[names]\nCN=localhost\n[ext]\nsubjectAltName=IP:127.0.0.1\n')
subprocess.run(['openssl','req','-new','-newkey','rsa:2048','-x509','-days','1','-nodes','-keyout',key,'-out',cert,'-config',conf],check=True,stderr=subprocess.DEVNULL)
token='temporary-tls-integration-test'
config=home/'config.json'
config.write_text('{"projects":{}}')
env={**os.environ,'SEMIO_DASHBOARD_DATA':str(home),'SEMIO_DASHBOARD_TOKEN':token,'SEMIO_DASHBOARD_CONFIG':str(config)}
exe=sys.argv[1]
assert subprocess.run([exe,'web','0.0.0.0:0'],env=env,timeout=4,capture_output=True).returncode==1
env.update(SEMIO_DASHBOARD_KEY=str(key),SEMIO_DASHBOARD_CERT=str(cert))
p=subprocess.Popen([exe,'web','127.0.0.1:0'],env=env,stderr=subprocess.PIPE,text=True)
try:
 url=p.stderr.readline().split()[0]
 assert url.startswith('https://')
 req=urllib.request.Request(url+'/api/state',headers={'Authorization':'Bearer '+token})
 with urllib.request.urlopen(req,context=ssl.create_default_context(cafile=str(cert)),timeout=5) as response:
  assert json.load(response)['nodes'][0]['id']=='local'
 print('PASS HTTPS, trusted client, unencrypted external bind rejected')
finally:
 p.terminate()
 p.wait(timeout=5)
