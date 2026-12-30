export function admittedCapturedLanePathV1(path,bind,environment=process.env){
 const lane=laneOf(environment);if(!lane||!text(path))return path;
 const distance=relative(lane.snapshot,path);
 if(distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))return path;
 const source=join(lane.live,distance),image=bind(lane.live);
 return image?.digest(source)===undefined?path:source;
}
