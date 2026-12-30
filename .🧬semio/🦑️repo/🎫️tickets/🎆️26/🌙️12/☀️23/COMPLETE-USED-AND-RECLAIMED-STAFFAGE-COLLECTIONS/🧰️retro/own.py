"""🧊️ Retro kit setting of this ticket: `import own` after `import retro_c_kit`. A solid never carries the role `detail` or `texture`: the engine hides every solid whose role has no pen in the realistic drawing of the scale (often `null` at 1:200 and 1:500). The 2D shape keeps its own role and with it the key line."""
import retro_c_kit as kit
solid = kit.Fig.solid
kit.Fig.solid = lambda self, id, kind, bone, swatch, material, role, *rest, **more: solid(self, id, kind, bone, swatch, material, "body", *rest, **more)
