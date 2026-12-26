L=/Users/ueli/Documents/semio; made=(); cd /private/tmp/l2n
for e in $L/node_modules/*; do n=${e##*/}; d=/private/tmp/l2n/node_modules/$n; if [[ $n == @* && -d $d && ! -L $d ]]; then for i in $e/*; do [ -e $d/${i##*/} -o -L $d/${i##*/} ] || { ln -s $i $d/${i##*/}; made+=($d/${i##*/}); }; done; else [ -e $d -o -L $d ] || { ln -s $e $d; made+=($d); }; fi; done
cd "$1" && SEMIO_OFFLOAD=never /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test "$2" 2>&1; for l in $made; do rm $l; done
