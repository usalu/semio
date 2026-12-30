        let mut image = SvgBuffer { maximum, ..Default::default() };
        write!(&mut image, "<image href=\"{}\" x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\"{transform}{opacity}/>",
            escaped(source), number(&layer["width"]), number(&layer["height"]))
            .map_err(|_| image.failure.take().unwrap_or_else(|| fault("the SVG image could not be collected")))?;
        image.output
