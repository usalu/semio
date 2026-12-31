/** ☀️ The part of suncalc 1.9 the daily climate case compares the sun with. */
declare module "suncalc" {
  const SunCalc: {
    getTimes(date: Date, latitude: number, longitude: number): { readonly sunrise: Date; readonly sunset: Date; readonly solarNoon: Date };
    getPosition(date: Date, latitude: number, longitude: number): { readonly altitude: number; readonly azimuth: number };
  };
  export default SunCalc;
}
