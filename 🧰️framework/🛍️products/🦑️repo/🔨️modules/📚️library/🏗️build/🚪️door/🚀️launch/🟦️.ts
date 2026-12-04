/** 🚪️ Names the public repository executable and its fixed arguments when a caller supplies a launch port. */
export type RepoExecutableV1=readonly [string,...string[]];

/** 🧭️ Binds a child repository command to its checkout and preserves each OS argument. */
export function publicRepoCommandV1(root:string,args:readonly string[],environment:Readonly<Record<string,string|undefined>>,command:RepoExecutableV1=[environment.SEMIO_REPO_BINARY||"repo"]):[string,string[]]{
 const [executable,...prefix]=command;
 return [executable,[...prefix,"--repo",root,...args]];
}

/** 🌱️ Binds an owned bootstrap child through the public launcher using its portable workspace environment. */
export function bootstrapRepoCommandV1<Environment extends NodeJS.ProcessEnv>(root:string,args:readonly string[],environment:Environment,command:RepoExecutableV1=[environment.SEMIO_REPO_BINARY||"repo"]):[string,string[],Omit<Environment,"SEMIO_WORKSPACE_ROOT"|"REPO_ROOT">&{SEMIO_WORKSPACE_ROOT:string;REPO_ROOT:string}]{
 const [executable,...prefix]=command;
 return [executable,[...prefix,...args],{...environment,SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root}];
}
