+++
title = "Nup Modeler"
kind = "Tool"
tagline = "The modelling and painting tool that makes Nup's karts, buildings and props."
status = "In development"
order = 2
+++
Nup Modeler builds the 3D art for Nup. It imports the game's models, checks them against the art rules, draws them with the game's own renderer, and exports exactly the files the game loads.

## What it does

- **Draws with the game's renderer,** so a model looks in the editor the way it will look in the game, at the game's resolution.
- **Checks the art rules live:** triangle limits for each kind of object, texture sizes from 32 to 128 pixels, texel density and where the origin sits.
- **Paints textures** with the game's shared colour palette.
- **Exports glTF** that the game client loads without conversion, and keeps autosaves so work is never lost.

The Modeler is built on the same engine crates as the game, so the two never disagree about how a model is drawn.
