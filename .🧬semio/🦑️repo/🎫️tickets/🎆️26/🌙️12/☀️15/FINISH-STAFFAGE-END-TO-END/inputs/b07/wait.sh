#!/bin/sh
cd "$(dirname "$0")"
F='^Queued\|^Run \|^\[capacity\]\|^Waiting\|^The installation'
for i in $(seq 1 17); do if grep -v "$F" eval-all-2.txt | grep -q . || ls | grep -q "styles-all\|check-"; then break; fi; sleep 10; done
grep -v "$F" eval-all-2.txt | cut -c1-600 | grep -v "^    [a-z-]*: elevation IoU \(0.99\|1.00\)[0-9] H [0-9]*mm | front IoU \(0.99\|1.00\)[0-9] H [0-9]*mm | plan IoU \(0.99\|1.00\)" | head -90; ls | grep -v "^eval\|^run\|^base\|^ruler\|^wait\|^counts" | tr '\n' ' '
