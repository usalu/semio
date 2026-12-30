        format!("<image href=\"{}\" x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\"{transform}{opacity}/>", escaped(source), number(&layer["width"]), number(&layer["height"]))
