# Football crossbar shot

The size 5 ball leaves the turf from 6 m at 0.02 s, hits the lower front edge of the crossbar at 0.24 s, releases at 0.25 s, contacts the turf between 0.72 and 0.74 s, and lands for the final roll at 1.15 s. It comes to rest at 1.6 s. The load glyph now sits at the nearest point of the tessellated 1:50 crossbar. The strike pose uses the same ball centre as the clip.

At impact the ball centre is (0.110157, 1.912743, 1.600000) m. The crossbar contact point is (0.036518, 1.994446, 1.598634) m. The centre is one 110 mm radius from that mesh through the 10 ms contact interval. The mesh/ball clearance check samples every 2 ms and found no penetration into the frame or ground. All four goal supports stay fixed.

Across the three free-flight intervals, maximum error against 9.80665 m/s² gravity is 0.044 mm vertically and 0.00013 mm horizontally. The ground contact and bar load times agree with the physical states. The final 250 mm roll uses a matching surface arc with 0.000005 mm maximum error. The realistic 1:50 seam and volume panel rotate, as do the authored manga, retro and goofy panels in their available scales. Aquarell uses an unmarked ball and futuristic depicts it as a faceted glyph.

The independent regression uses three.js triangle closest-point queries over the native tessellated crossbar and reconstructs the expected free flight from each pair of endpoints. The existing indoor and beach volleyball bounce vectors also passed. All six goal renditions passed semantic and native projection checks.
