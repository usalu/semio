page.setDefaultTimeout(6000);
const field=(n)=>page.getByRole("tabpanel",{name:"Inspector"}).getByRole("treeitem",{name:n,exact:true}).locator("input").first();
const val=async(n)=>field(n).inputValue({timeout:1500}).catch(()=>"-");
const xyz=async()=>[await val("Position X"),await val("Position Y"),await val("Position Z")].join(",");
const log=[];
