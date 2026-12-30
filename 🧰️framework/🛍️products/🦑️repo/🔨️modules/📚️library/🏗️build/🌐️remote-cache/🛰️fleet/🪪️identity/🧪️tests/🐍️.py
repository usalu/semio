"""🐍️ Independent Ed25519 verification after the reference code of RFC 8032 (https://www.rfc-editor.org/rfc/rfc8032#section-6): it shares no code with `../🟦️.ts` or with OpenSSL and needs the standard library only.

Reads a JSON list of {publicKey (base64url SPKI DER), signature (base64url), message} on stdin and prints the list of verdicts."""
import base64,hashlib,json,sys

p=2**255-19
L=2**252+27742317777372353535851937790883648493
d=-121665*pow(121666,p-2,p)%p
root=pow(2,(p-1)//4,p)

def add(a,b):
    A,B=(a[1]-a[0])*(b[1]-b[0])%p,(a[1]+a[0])*(b[1]+b[0])%p
    C,D=2*a[3]*b[3]*d%p,2*a[2]*b[2]%p
    E,F,G,H=B-A,D-C,D+C,B+A
    return (E*F%p,G*H%p,F*G%p,E*H%p)

def multiply(scalar,point):
    total=(0,1,1,0)
    while scalar:
        if scalar&1:total=add(total,point)
        point=add(point,point);scalar>>=1
    return total

def same(a,b):
    return (a[0]*b[2]-b[0]*a[2])%p==0 and (a[1]*b[2]-b[1]*a[2])%p==0

def recover(y,sign):
    if y>=p:return None
    square=(y*y-1)*pow(d*y*y+1,p-2,p)%p
    if square==0:return None if sign else 0
    x=pow(square,(p+3)//8,p)
    if (x*x-square)%p:x=x*root%p
    if (x*x-square)%p:return None
    return p-x if x&1!=sign else x

def decode(data):
    value=int.from_bytes(data,"little");y=value&((1<<255)-1);x=recover(y,value>>255)
    return None if x is None else (x,y,1,x*y%p)

g=4*pow(5,p-2,p)%p
G=(recover(g,0),g,1,recover(g,0)*g%p)

def verify(public,message,signature):
    if len(public)!=32 or len(signature)!=64:return False
    A,R,S=decode(public),decode(signature[:32]),int.from_bytes(signature[32:],"little")
    if A is None or R is None or S>=L:return False
    k=int.from_bytes(hashlib.sha512(signature[:32]+public+message).digest(),"little")%L
    return same(multiply(S,G),add(R,multiply(k,A)))

def raw(text):
    return base64.urlsafe_b64decode(text+"="*(-len(text)%4))

print(json.dumps([verify(raw(row["publicKey"])[-32:],row["message"].encode(),raw(row["signature"])) for row in json.load(sys.stdin)]))
