// 🅰️ derived from 📖️.grammar.semio — kebab rule names rendered in camelCase.
grammar WfcWfc2dMutations;
line : keyword (' ' arguments)? ;
keyword : 'change-seed' | 'create-slot' | 'delete-slot' | 'move-slot' | 'resize-slot' | 'connect-slots' | 'disconnect-slots' | 'pin-slot' | 'unpin-slot' | 'create-tile' | 'delete-tile' | 'change-tile-weight' | 'change-tile-media' | 'create-rule' | 'delete-rule' | 'drag-slots' | 'set-slot-positions' | 'change-tile-label' | 'change-rule' | 'change-edge-relation' | 'change-solver' | 'restrict-slot' | 'set-slot-pins' | 'replace-content' | 'set-slot-restrictions' ;
arguments : OCTET+ ;
OCTET : . ;
