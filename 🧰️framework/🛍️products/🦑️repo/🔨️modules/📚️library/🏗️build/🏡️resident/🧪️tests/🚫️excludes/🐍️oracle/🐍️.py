"""🐍️ Independent oracle: counts the rooted exclusions of the resident command source by reading the text, not importing it. usage: python3 -I oracle.py <path> -> {"rooted":[...]}"""
import json, re, sys
text = open(sys.argv[1], encoding="utf-8").read()
body = re.search(r"rooted:Object\.freeze\(\[(.*?)\]\)", text, re.S).group(1)
json.dump({"rooted": re.findall(r'"([^"]+)"', body)}, sys.stdout, ensure_ascii=False)
