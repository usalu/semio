# Main Roof Ridge Analytic Check

Both SHA-pinned captures agree in managed IfcOpenShell run 20261212T232019758Z-22327-rvm4uu. Authored rectangle [0,10]×[0,8] with .5 overhang gives eaves x [−.5,10.5], y [−.5,8.5]. Pitch .6109 and half span 4.5 give rise 4.5*tan(.6109)=3.1511670509580374. Skeleton VERTICAL_SPEED=1e−8 moves the gable ends inward 3.151167050958037e−8, producing serialized ridge endpoints x −.499999968 and 10.499999968, y 4. Layer-zero upper eave z 3.648 plus rise gives 6.799167050958, serialized 6.799167051; lower ridge is 6.759167051. The height differs from serialized value by under 4.2e−11, while omitting gable drift differs by 3.2e−8.

The first upper cap triangle is (1,2,3), lower (4,5,6), followed by upper (1,3,7), lower (8,4,6); a side quad is (2,5,4),(2,4,3). The full captured 20-face order agrees between both files. This is historical geometric evidence, not a staged producer result.
