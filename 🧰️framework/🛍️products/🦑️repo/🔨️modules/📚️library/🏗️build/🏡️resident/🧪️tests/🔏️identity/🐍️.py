#!/usr/bin/env python3
"""🐍️ Independent oracle of the stable code identity. It shares no code with `../../🔐️consent/🔏️identity`: it derives the designated requirement from the identifier and the certificate hash, hashes a PEM certificate with the standard library (and asks `openssl x509 -fingerprint` when that is installed), classifies `codesign -d -r-` output, sanitizes the certificate subject, renders the OpenSSL configuration and the `ProgramArguments` of a job under the host, all from the language-agnostic vectors `🔣️.json`.
usage: 🐍️.py check          every vector holds (exit 0) or the first mismatch is printed (exit 1)
       🐍️.py requirement <kind> <sha1>    print the designated requirement
       🐍️.py sha1 <pem file>              print the certificate hash
Python 3.9 compatible."""
import base64,hashlib,json,os,re,shutil,subprocess,sys,unittest
HERE=os.path.dirname(os.path.abspath(__file__))
IDENTIFIERS={"repo":"tech.semio.repo","host":"tech.semio.fleet.host","status":"tech.semio.fleet.worker-status.client"}
HOST_PATH="Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"
EXTENSIONS=["basicConstraints=critical,CA:false","keyUsage=critical,digitalSignature","extendedKeyUsage=critical,codeSigning"]
PREFIX="designated => "

def vectors():
    with open(os.path.join(HERE,"🔣️.json"),encoding="utf-8") as handle: return json.load(handle)

def requirement(kind,sha1):
    if kind not in IDENTIFIERS: raise ValueError("kind")
    if re.fullmatch(r"[0-9a-f]{40}",sha1) is None: raise ValueError("sha1")
    return PREFIX+'identifier "'+IDENTIFIERS[kind]+'" and certificate leaf = H"'+sha1+'"'

def verify_expression(text): return text[len(PREFIX):] if text.startswith(PREFIX) else text

def certificate_sha1(pem):
    body="".join(line for line in pem.splitlines() if line and not line.startswith("-----"))
    return hashlib.sha1(base64.b64decode(body)).hexdigest()

def classify(text):
    if re.search(r"code object is not signed|not signed at all",text,re.I): return "unsigned"
    rows=[re.sub(r"^#\s*","",row).strip() for row in text.splitlines()]
    line=next((row for row in rows if row.startswith(PREFIX)),None)
    if line is None: return "unknown"
    names="|".join(re.escape(name) for name in IDENTIFIERS.values())
    if re.fullmatch(r'designated => identifier "(?:'+names+r')" and certificate leaf = H"[0-9a-f]{40}"',line): return "stable"
    if re.search(r"\b(anchor|certificate)\b",line): return "certificate"
    return "cdhash" if re.fullmatch(r'designated => (cdhash H"[0-9a-f]+"(?: or )?)+',line) else "unknown"

def subject(host): return "semio code signing "+(re.sub(r"[^A-Za-z0-9.-]","-",host)[:64-len("semio code signing ")] or "machine")

def configuration(name):
    return "\n".join(["[req]","distinguished_name=dn","x509_extensions=ext","prompt=no","[dn]","CN="+name,"[ext]"]+EXTENSIONS)+"\n"

def host_program(home,program): return [home.rstrip("/")+"/"+HOST_PATH]+list(program)

def escape(text): return text.replace("&","&amp;").replace("<","&lt;").replace(">","&gt;").replace('"',"&quot;")

def program_arguments(items): return "<key>ProgramArguments</key><array>"+"".join("<string>"+escape(item)+"</string>" for item in items)+"</array>"

class Vectors(unittest.TestCase):
    def test_classify(self):
        for row in vectors()["classify"]: self.assertEqual(classify(row["text"]),row["expected"],row["name"])
    def test_derive(self):
        for row in vectors()["derive"]:
            self.assertEqual(requirement(row["kind"],row["sha1"]),row["requirement"])
            self.assertEqual(verify_expression(row["requirement"]),row["verify"])
    def test_refused(self):
        for row in vectors()["refused"]:
            with self.assertRaises(ValueError): requirement(row["kind"],row["sha1"])
    def test_certificate_hash(self):
        row=vectors()["certificate"]
        self.assertEqual(certificate_sha1(row["pem"]),row["sha1"])
    @unittest.skipUnless(shutil.which("openssl"),"openssl is not installed")
    def test_certificate_hash_against_openssl(self):
        row=vectors()["certificate"]
        out=subprocess.run(["openssl","x509","-noout","-fingerprint","-sha1"],input=row["pem"],capture_output=True,text=True).stdout
        self.assertEqual(out.strip().split("=")[1].replace(":","").lower(),row["sha1"])
    def test_subject_and_configuration(self):
        data=vectors()
        for row in data["subject"]: self.assertEqual(subject(row["host"]),row["subject"])
        self.assertEqual(configuration(data["configuration"]["subject"]),data["configuration"]["text"])
    def test_host_program(self):
        for row in vectors()["hostProgram"]:
            items=host_program(row["home"],row["program"])
            self.assertEqual(items,row["expected"])
            self.assertEqual(program_arguments(items),row["plist"])

if __name__=="__main__":
    if len(sys.argv)>=2 and sys.argv[1]=="requirement": print(requirement(sys.argv[2],sys.argv[3]))
    elif len(sys.argv)>=2 and sys.argv[1]=="sha1": print(certificate_sha1(open(sys.argv[2]).read()))
    else:
        sys.argv=[sys.argv[0]]
        unittest.main(verbosity=1)
