// 🅰️ ANTLR4 mirror of the normative 📖️.grammar.semio (same production names,
// kebab-case -> camelCase). The grammar/slug identity below (`grammar` line + `DOCUMENT`
// lexer rule) is preserved verbatim from the prior identity fix; the .semio itself defines
// no `header`/`body`/`payload` envelope for this facet (`start line`), so DOCUMENT is
// kept for traceability but is not referenced by the transcribed rules below.
grammar Trinity_rewriting_mutations;

DOCUMENT: 'schema' [ ]+ 'trinity.rewriting.mutations' ;

line: editWorkingGraph | createRuleNode | changeRuleNode | deleteRuleNode | createRuleEdge | changeRuleEdge | deleteRuleEdge | renameRuleVariable | editCondition | setAssignment | removeAssignment | setParameterSpec | removeParameterSpec | changeStrategy | changeParameterBinding | removeParameterBinding | changeRuleLayoutPoint | removeRuleLayoutPoint | dragRuleNodes | setRuleLayoutPoints ;
editWorkingGraph: 'edit-working-graph' SP text ;
createRuleNode: 'create-rule-node' SP text ;
changeRuleNode: 'change-rule-node' SP text ;
deleteRuleNode: 'delete-rule-node' SP text ;
createRuleEdge: 'create-rule-edge' SP text ;
changeRuleEdge: 'change-rule-edge' SP text ;
deleteRuleEdge: 'delete-rule-edge' SP text ;
renameRuleVariable: 'rename-rule-variable' SP text ;
editCondition: 'edit-condition' SP text ;
setAssignment: 'set-assignment' SP text ;
removeAssignment: 'remove-assignment' SP text ;
setParameterSpec: 'set-parameter-spec' SP text ;
removeParameterSpec: 'remove-parameter-spec' SP text ;
changeStrategy: 'change-strategy' SP text ;
changeParameterBinding: 'change-parameter-binding' SP key SP value ;
removeParameterBinding: 'remove-parameter-binding' SP key ;
changeRuleLayoutPoint: 'change-rule-layout-point' SP key SP pointBlock ;
removeRuleLayoutPoint: 'remove-rule-layout-point' SP key ;
dragRuleNodes: 'drag-rule-nodes' SP targets SP number SP number ;
setRuleLayoutPoints: 'set-rule-layout-points' SP placementTable SP targets ;
pointBlock: '{' NL number SP number '}' ;
placementTable: '{' ( NL key SP number SP number )* '}' ;
targets: '[' ( key SP? )* ']' ;
key: OCTET+ ;
value: OCTET+ ;
number: OCTET+ ;
text: OCTET+ ;

// 📐 Framework dialect-primitive terminals (not defined in the .semio itself — see
// the ticket report for this deviation, same treatment as the repo's cad-mutations pair).
NL: '\r'? '\n' ;
OCTET: . ;
SP: ' ' ;
