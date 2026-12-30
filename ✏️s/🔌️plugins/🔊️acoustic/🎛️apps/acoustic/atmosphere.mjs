const DB_TO_ENERGY_EXPONENT = Math.LN10 / 10;

/** 🌫️ Pure-tone atmospheric absorption at standard pressure for nominal octave centers. */
export function airAttenuationBands(temperature, relativeHumidity, frequencies) {
  const kelvin = temperature + 273.15;
  const ratio = kelvin / 293.15;
  const saturationRatio = 10 ** (4.6151 - 6.8346 * (273.16 / kelvin) ** 1.261);
  const water = relativeHumidity * saturationRatio;
  const oxygen = 24 + 40400 * water * (0.02 + water) / (0.391 + water);
  const nitrogen = (9 + 280 * water * Math.exp(-4.17 * (ratio ** (-1 / 3) - 1))) / Math.sqrt(ratio);
  const classical = 1.84e-11 * Math.sqrt(ratio);
  const temperatureScale = ratio ** -2.5;
  const oxygenWeight = 0.01275 * Math.exp(-2239.1 / kelvin);
  const nitrogenWeight = 0.1068 * Math.exp(-3352 / kelvin);

  return frequencies.map((frequency) => {
    const squared = frequency * frequency;
    const relaxation = oxygenWeight / (oxygen + squared / oxygen) + nitrogenWeight / (nitrogen + squared / nitrogen);
    return 8.686 * squared * (classical + temperatureScale * relaxation);
  });
}

/** 📉 Converts an atmospheric path loss in dB to a remaining energy fraction. */
export function airborneEnergy(attenuationDbPerMeter, distance) {
  return Math.exp(-DB_TO_ENERGY_EXPONENT * attenuationDbPerMeter * distance);
}
