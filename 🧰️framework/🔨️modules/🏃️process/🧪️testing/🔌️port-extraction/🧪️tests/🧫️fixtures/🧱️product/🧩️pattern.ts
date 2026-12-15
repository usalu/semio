const {alpha,beta:[first,...rest],gamma:renamed}={alpha:1,beta:[2,3,4],gamma:5};

/** 🧩️ Fixture product function that reads a nested destructuring declaration. */
export const patternV1=():number=>alpha*1000+first*100+rest.length*10+renamed;
