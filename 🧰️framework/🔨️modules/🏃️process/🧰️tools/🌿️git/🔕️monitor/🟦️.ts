/** 🔕️ The environment under which git never asks the file monitor (`core.fsmonitor`) and writes no index on the side. A monitor may take a question and never answer; every question that reads the index (`ls-files`, `status`, `diff`, `grep`, `check-ignore`) then waits without end. The answer is the same without it, git looks at the files itself. A caller that sets `core.fsmonitor` in the same way keeps its own value, and other settings handed over this way stay.
 * @see https://git-scm.com/docs/git-config#Documentation/git-config.txt-GITCONFIGCOUNT
 * @see https://git-scm.com/docs/git-fsmonitor--daemon */
export function gitQuietEnvironmentV1<T extends string|undefined>(environment:Readonly<Record<string,T>>):Record<string,T|string>{
 const written=environment.GIT_CONFIG_COUNT||"0",count=/^\d{1,4}$/u.test(written)?Number(written):undefined,result:Record<string,T|string>={GIT_OPTIONAL_LOCKS:"0",...environment};
 if(count===undefined)return result;
 for(let index=0;index<count;index++)if(environment["GIT_CONFIG_KEY_"+index]?.toLowerCase()==="core.fsmonitor")return result;
 return {...result,GIT_CONFIG_COUNT:String(count+1),["GIT_CONFIG_KEY_"+count]:"core.fsmonitor",["GIT_CONFIG_VALUE_"+count]:"false"};
}
