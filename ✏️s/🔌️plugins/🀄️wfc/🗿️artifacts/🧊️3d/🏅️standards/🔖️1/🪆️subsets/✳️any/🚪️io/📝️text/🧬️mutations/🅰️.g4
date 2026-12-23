grammar Wfc3dMutations;

line : keyword (SP arguments)? ;
keyword : 'create-slot' | 'delete-slot' | 'move-slot' | 'resize-slot' | 'connect-slots' | 'disconnect-slots' | 'pin-slot' | 'unpin-slot' | 'create-tile' | 'delete-tile' | 'change-tile-weight' | 'change-tile-media' | 'create-rule' | 'delete-rule' | 'change-seed' | 'drag-slots' | 'set-slot-positions' | 'change-tile-label' | 'change-rule' | 'change-edge' | 'change-solver' | 'restrict-slot' | 'set-slot-pins' | 'set-slot-restrictions' | 'replace-content' ;
arguments : OCTET+ ;

SP : ' ' ;
OCTET : . ;
