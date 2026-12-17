# Workshop Recipe Census

All 114 recipes match by machine and capability in the Rust source and in both copies of the packed catalogue. This census locates the inputs for the next physical admission, preview and replay audits.

| Catalogue | Machines | Capabilities |
| --- | ---: | ---: |
| concrete | 20 | 28 |
| robotic | 13 | 27 |
| wood | 20 | 28 |
| metal | 21 | 31 |

| Recipe | Uses | Installed capabilities |
| --- | ---: | --- |
| airBend | 1 | pressBrake.airBend |
| angleGrinderParting | 1 | angleGrinder.grindCut |
| annularDrill | 2 | coreDrill.core, magDrill.annularCut |
| bandSawCurve | 1 | bandSaw.curveCut |
| biscuitJoinerSlot | 1 | biscuitJoiner.biscuitSlot |
| blindRivet | 1 | rivetGun.blindRivet |
| boreDrill | 8 | rotaryHammer.anchorHole, demouldingRig.stripWall, liftingSystem.liftingSocket, sixAxisMill.bore, waterjet.pierce, laserCutter.laserPierce, cncRouter.bore, tappingMachine.tap |
| boxAttach | 10 | formworkSystem.formworkPanel, rebarRig.coverSpacer, concretePump.pourLayer, assembler.place, gluePress.glueUp, finishingBooth.sprayFinish, finishingBooth.oilFinish, migWelder.weldPlate, powderCoater.powderCoat, galvanizingKettle.hotDipGalvanize |
| chainBarCrosscut | 2 | diamondChainSaw.chainCut, chainSaw.roughCut |
| circularCrosscut | 1 | circularSaw.crosscut |
| coldSawCrosscut | 1 | coldSaw.coldCut |
| countersinkCut | 1 | deburringMachine.holeDeburr |
| curingCompoundSpray | 1 | curingSystem.curingCompound |
| cylinderAttach | 15 | anchorSetter.anchor, anchorSetter.chemicalAnchor, powderActuatedTool.drivePin, rebarRig.rebarPlace, liftingSystem.liftingLoop, screwdrivingRobot.driveScrew, weldingRobot.weldBead, dispensingRobot.glueBead, printingRobot.extrudeBead, dowelJig.dowel, screwGun.screw, nailGun.nail, migWelder.weldBead, tigWelder.tigBead, studWelder.stud |
| dadoCut | 1 | tableSaw.dado |
| diamondPowerCrosscut | 1 | diamondSaw.crosscut |
| diamondWireCrosscut | 1 | wireSaw.wireCut |
| discCut | 3 | floorSaw.floorCut, surfaceGrinder.grind, gantryCnc.saw |
| forstnerBore | 1 | drillPress.forstner |
| hollowChiselMortise | 1 | mortiser.mortise |
| horizontalBandCrosscut | 1 | metalBandSaw.bandCut |
| jointerPass | 1 | jointer.joint |
| orbitalSand | 1 | orbitalSander.sand |
| palletizeLayer | 1 | palletisingRobot.stackLayer |
| pillarCounterbore | 1 | pillarDrill.counterbore |
| plungeGroove | 1 | circularSaw.plungeGroove |
| pocketCut | 9 | demouldingRig.stripSlab, powerTrowel.troweling, powerTrowel.exposeAggregate, sixAxisMill.mill, gantryCnc.mill, drillingRobot.countersink, finishingRobot.robotSand, millingMachine.faceMill, millingMachine.pocketMill |
| pocketJigDrill | 1 | pocketHoleJig.pocketHole |
| routedPass | 1 | cncRouter.pocket |
| shearSheet | 1 | guillotineShear.shear |
| slidingMiter | 1 | miterSaw.miterCut |
| slotCut | 11 | floorSaw.jointCut, rotaryHammer.chiselChannel, sixAxisMill.contourSlot, gantryCnc.slot, finishingRobot.robotDeburr, cncRouter.slotRoute, dovetailRouter.dovetail, tenoner.tenon, angleGrinder.grindSlot, millingMachine.slotMill, deburringMachine.chamferEdge |
| sphereAttach | 6 | assembler.placeBall, weldingRobot.spotWeld, dispensingRobot.glueDrop, printingRobot.printBlob, migWelder.tackWeld, tigWelder.tigTack |
| sphereCut | 4 | demolitionHammer.spall, sixAxisMill.ballMill, cncRouter.engrave, millingMachine.ballMill |
| spotWeld | 1 | spotWelder.spotWeld |
| tableRip | 1 | tableSaw.rip |
| thicknesserPass | 1 | thicknesser.plane |
| throughProfile | 6 | waterjet.jetCut, laserCutter.laserCut, plasmaCutter.plasmaCut, fiberLaser.laserCut, oxyFuelTorch.flameCut, abrasiveWaterjet.waterjetCut |
| toolChange | 1 | toolChanger.toolChange |
| twistDrill | 6 | drillingRobot.drill, drillingRobot.blindBore, drillPress.bore, drillPress.blindBore, pillarDrill.bore, pillarDrill.blindBore |
| vibrateConcrete | 1 | pokerVibrator.vibrate |
| wallChaserTwinKerf | 1 | wallChaser.chase |
| wallSawPanel | 1 | wallSaw.wallCut |
| wetCure | 1 | curingSystem.wetCure |
