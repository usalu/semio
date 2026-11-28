exec(open('gen-actions-machines.py').read().split('if __name__')[0])
S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');return 'ok'")
def tryit(tag,fmt,dims,m,c,k):
    load_stock(tag,fmt,*dims)
    step(tag+"i install","const r=await window.__m.install(%s);return r"%J(m),timeoutMs=90000) if not m.startswith('Generic') else None
    step(tag+"a arm","window.__b=await window.__m.snap();await window.__m.arm(%s,%s);return 'armed'"%(J(m),J(c)),timeoutMs=90000)
    step(tag+"b click","return 'c'",pointer=CANVAS,settleMs=3500)
    step(tag+"b2 escape any armed placement","if(window.__m.util()!=='select'){window.__m.k=0}return String(window.__m.util())",keys=["Escape"],settleMs=1000)
    step(tag+"c result","await h.wait(8000);await h.actions();return h.json([window.__b,h.steps(),document.body.innerText.match(/\\d+\\/\\d+ Steps[^\\n]*/)])",timeoutMs=60000)
tryit("D1","step",(0.045,0.045,0.02),"Circular Saw","Crosscut","cut")
tryit("D2","step",(0.3,0.2,0.1),"Generic Saw","Cut","cut")
tryit("D3","obj",(0.3,0.2,0.1),"Generic Saw","Cut","cut")
save("process-actions-mdiag.json")
