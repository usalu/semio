console.log("Loading candidate profile test owner");
try{await import(process.env.SEMIO_PROFILE_TEST_OWNER!);}catch(error){console.error("Candidate test import failed",error);throw error;}
