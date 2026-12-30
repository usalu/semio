/** 🌐 Localizes disclosure of a sampled earlier-edition composite boundary. */
function replace(source:string,a:string,b:string){if(source.split(a).length!==2)throw Error('Composite disclosure anchor changed');return source.replace(a,b)}
export function compositeApp(source:string){
 source=replace(source,'findingAdvancedSelf: "A B-spline boundary is declared self-intersecting; its shape has not been validated.",','findingCompositeSample: "A curved profile is shown as a sampled surface preview.", findingAdvancedSelf: "A B-spline boundary is declared self-intersecting; its shape has not been validated.",');
 source=replace(source,'findingAdvancedSelf: "Eine B-Spline-Begrenzung ist als selbstschneidend angegeben; ihre Form wurde nicht geprüft.",','findingCompositeSample: "Ein gekrümmtes Profil wird als angenäherte Oberflächenvorschau angezeigt.", findingAdvancedSelf: "Eine B-Spline-Begrenzung ist als selbstschneidend angegeben; ihre Form wurde nicht geprüft.",');
 source=replace(source,'finding.code === "geometry.open-space-profile" ? locale : "en"','finding.code === "geometry.open-space-profile" || finding.code === "geometry.preview" && finding.message === "sampled-composite-profile-preview" ? locale : "en"');
 return replace(source,'finding.code === "geometry.open-space-profile" ? text.findingOpenSpace : finding.message','finding.code === "geometry.open-space-profile" ? text.findingOpenSpace : finding.code === "geometry.preview" && finding.message === "sampled-composite-profile-preview" ? text.findingCompositeSample : finding.message');
}
