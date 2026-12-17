WITH RECURSIVE tree(pid, charge) AS (
   SELECT 10, 1024
   UNION ALL
   SELECT json_extract(row.value,'$.pid'), json_extract(row.value,'$.rssKilobytes')
   FROM json_each($rows) row JOIN tree ON json_extract(row.value,'$.parent')=tree.pid
   WHERE NOT (json_extract(row.value,'$.operation')='unadmitted-run'
    AND json_extract(row.value,'$.observed') AND json_extract(row.value,'$.birth')=json_extract(row.value,'$.liveBirth')
    AND json_extract(row.value,'$.lent') IS NULL AND json_extract(row.value,'$.nested') IS NULL
    AND json_extract(row.value,'$.foreign') IS NULL))
   SELECT sum(charge)/1024 AS megabytes FROM tree;
