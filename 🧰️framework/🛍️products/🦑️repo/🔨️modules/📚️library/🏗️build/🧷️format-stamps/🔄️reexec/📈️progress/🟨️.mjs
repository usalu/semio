let published=0;
/** 📈️ Records that this process published something others can read (a sealed file written): the one kind of progress that lets a long run that must restart start a new restart count. */
export function noteRestartProgressV1(){published+=1;}
/** 🔢️ Counts the publications this process made so far: a run that waited minutes and published nothing made no progress however long it ran. */
export function restartProgressV1(){return published;}
