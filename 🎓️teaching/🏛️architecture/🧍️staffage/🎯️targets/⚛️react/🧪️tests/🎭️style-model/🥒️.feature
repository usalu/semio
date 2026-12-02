Feature: The 3D model, the axonometric view, the 3D playground and the 3D downloads follow the chosen style
  A style is a handcrafted rendition with its own volumes. The model of the stage, the axonometric drawing, the playground and the GLB, FBX and model downloads are built from them; measured views stay realistic inside the same model. Nothing is substituted: a scale without handcrafted volumes disables the style with the scales that have them.

  Scenario: The model viewpoints are offered only where the rendition has volumes
    Given a goofy rendition drawn and modelled only at 1:50
    When the viewpoint is the 3D model or the axonometric drawing at 1:50 and at 1:60
    Then goofy is offered at 1:50 and refused at 1:60 with the scales that have volumes, while a planar viewpoint at 1:60 is still offered

  Scenario: A rendition is offered at exactly the scales it has
    Given a goofy rendition drawn and modelled at 1:50, 1:200 and 1:500 but not at 1:100
    When the style is asked for at 1:100 in a drawing, in the 3D model and at the other scales
    Then it is offered at 1:50, 1:200 and 1:500 and refused at 1:100 naming the scales it has, in English and German

  Scenario: The viewer no longer says that the 3D model stays realistic
    Given the viewer of an asset with a goofy rendition at the 3D model viewpoint
    When the style is goofy at 1:50, goofy at 1:60, or the view is thermal
    Then goofy is chosen without a note about realism, disabled with the scales that have volumes, or disabled with the measured-view reason, in English and German

  Scenario: The model is made in the style
    Given a model request in a style
    When its key, its options and its download names are made
    Then the style is part of every one of them and realistic is explicit

  Scenario: The 3D playground carries the style
    Given a playground in the style retro
    When it is written to the address, read again and sanitized from storage
    Then st=retro survives, realistic writes nothing and an unknown style is dropped and reported in words

  Scenario: A handcrafted model is built and downloaded in its style
    Given the catalog asset and style whose rendition has volumes
    When its model is prepared and its GLB is made in the style
    Then the body scene differs from the realistic one, the analytic scenes are the realistic ones, and the GLB validates with the Khronos glTF validator and loads in three.js
