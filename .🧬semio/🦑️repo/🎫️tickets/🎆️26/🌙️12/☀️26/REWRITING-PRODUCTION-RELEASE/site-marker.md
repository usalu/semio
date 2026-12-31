# Site build marker

Site staging excludes the exact root .semio-artifact.json before copying or packing; nested matching names remain deliverable and destination external files are preserved. The regression failed before the change and passed after it (20261230T173919724Z-26181-hzn10m), including an unchanged publication when the marker changes. Existing static-local browser-route coverage also passed (20261230T173929889Z-27216-7x5fy1).
