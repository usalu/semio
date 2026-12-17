const drawingTextFamilies = ["Anta", "Kelly Slab", "Share Tech Mono", "Noto Emoji"] as const;

export type DrawingTextFamily = typeof drawingTextFamilies[number];

export interface DrawingTextLayout {
    readonly content: string;
    readonly family: DrawingTextFamily;
    readonly x: number;
    readonly y: number;
    readonly size: number;
    readonly transform: readonly [number, number, number, number, number, number];
}

function finiteCoordinate(value: unknown): number {
    if (typeof value !== "number" || !Number.isFinite(value)) {
        throw new TypeError("Drawing text coordinates must be finite numbers");
    }
    return value;
}

/** 🧬️ Decodes the shared drawing text layout.
 * @see ./🧬️schema/🔣️.json */
export function decodeDrawingTextLayout(value: unknown): DrawingTextLayout {
    if (typeof value !== "object" || value === null || Array.isArray(value)) {
        throw new TypeError("Drawing text layout must be an object");
    }
    const fields = value as Record<string, unknown>;
    const { content, family, x, y, size, transform } = fields;
    if (Object.keys(fields).length !== 6 || typeof content !== "string") {
        throw new TypeError("Drawing text layout requires its six declared fields");
    }
    const namedFamily = drawingTextFamilies.find(name => name === family);
    if (namedFamily === undefined) throw new TypeError("Unknown drawing text family");
    const textSize = finiteCoordinate(size);
    if (textSize <= 0) throw new RangeError("Drawing text size must be positive");
    if (!Array.isArray(transform) || transform.length !== 6) {
        throw new TypeError("Drawing text transform requires six coefficients");
    }
    const [a, b, c, d, e, f] = transform;
    return {
        content,
        family: namedFamily,
        x: finiteCoordinate(x),
        y: finiteCoordinate(y),
        size: textSize,
        transform: [finiteCoordinate(a), finiteCoordinate(b), finiteCoordinate(c),
            finiteCoordinate(d), finiteCoordinate(e), finiteCoordinate(f)],
    };
}

/** 📤️ Encodes a drawing text layout in its canonical JSON shape. */
export function encodeDrawingTextLayout(value: DrawingTextLayout): DrawingTextLayout {
    return decodeDrawingTextLayout(value);
}
