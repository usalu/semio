"""🩺️ The distinct errors of one file of a stage test log, counted, numbers folded. Usage: python3 -I reds-errors.py <log> <position in the run>"""
import collections,re,sys
t=open(sys.argv[1],encoding='utf8',errors='replace').read();x=[x for x in re.split(r'^\[stage\] (?=\(\d+/\d+\))',t,flags=re.M) if x.startswith('('+sys.argv[2]+'/')][0]
[print(v,k) for k,v in collections.Counter(re.sub(r'\d+','#',l)[:230] for l in x.split('\n') if re.match(r'^(error|\w*Error|Expected|Received)\b',l)).most_common(20)]
