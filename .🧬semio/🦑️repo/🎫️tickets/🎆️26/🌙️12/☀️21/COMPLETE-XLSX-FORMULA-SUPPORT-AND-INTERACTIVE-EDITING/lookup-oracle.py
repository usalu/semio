"""🔎 Check representative lookup values against formulas 1.3.4."""
import formulas

cases = {
    '=MATCH("blue",{"red";"";"blue"},0)': 3,
    '=VLOOKUP("blue",{"red",11;"",0;"blue",33},2,FALSE)': 33,
    '=HLOOKUP("blue",{"red","","blue";11,0,33},2,FALSE)': 33,
    '=MATCH("b*",{"red";"";"blue"},0)': 3,
}
cases.update({
    '=MATCH(4,{1;"";3;5})': 3,
    '=VLOOKUP(4,{1,10;"",0;3,30;5,50},2)': 30,
    '=HLOOKUP(4,{1,"",3,5;10,0,30,50},2,TRUE)': 30,
    '=MATCH(4,{9;5;1},-1)': 2,
    '=INDEX({10,20;30,40},2,2)': 40,
    '=INDEX({10,20},2)': 20,
    '=XMATCH(3,{1;0;3;5})': 3,
    '=XMATCH(4,{1;0;3;5},-1)': 3,
    '=XLOOKUP(3,{1;0;3;5},{10;0;30;50})': 30,
})
cases.update({
    '=ADDRESS(3,28)': '$AB$3',
    '=ADDRESS(3,28,4)': 'AB3',
    '=ADDRESS(3,28,2,FALSE)': 'R3C[28]',
    '=ADDRESS(3,28,1,TRUE,"Sheet1")': "'Sheet1'!$AB$3",
    '=ADDRESS(3,28,1,TRUE,"")': '$AB$3',
    '=XMATCH(4,{1;3;5},-1,2)': 2,
    '=XMATCH(4,{1;3;5},1,2)': 3,
    '=XMATCH(4,{9;5;1},-1,-2)': 3,
    '=XMATCH(4,{9;5;1},1,-2)': 2,
})
for expression, expected in cases.items():
    assert formulas.Parser().ast(expression)[1].compile()() == expected
