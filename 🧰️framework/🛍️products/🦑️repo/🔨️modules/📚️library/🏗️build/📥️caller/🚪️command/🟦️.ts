import {replacementEnvironmentV1} from "../../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs";

/** 🚪️ Names the public repository executable and its fixed arguments when a caller supplies a launch port. */
export type RepoExecutableV1=readonly [string,...string[]];

/** 🧭️ Binds a child repository command to its checkout and preserves each OS argument. The child is a command of its own, so the third element is the environment it runs with: the caller's without the partition pin of the sealed command that starts it (the pin names that command's door and kernels, a child admits its own implementation; processes a command continues itself are started by its door, which sets the pin). Spawn the child with that environment.
 * @see ../../🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json `replacementUnset` */
export function publicRepoCommandV1(root:string,args:readonly string[],environment:Readonly<Record<string,string|undefined>>,command:RepoExecutableV1=[environment.SEMIO_REPO_BINARY||"repo"]):[string,string[],Record<string,string|undefined>]{
 const [executable,...prefix]=command;
 return [executable,[...prefix,"--repo",root,...args],replacementEnvironmentV1(environment)];
}

/** 🌱️ Binds an owned bootstrap child through the public launcher using its portable workspace environment. The child is a command of its own: the partition pin of the sealed command that starts it names that command's door and kernels, so it is left out and the child admits its own implementation (the pin keeps guarding the processes that one command starts itself, e.g. its workers).
 * @see ../../🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json `replacementUnset` */
export function bootstrapRepoCommandV1<Environment extends NodeJS.ProcessEnv>(root:string,args:readonly string[],environment:Environment,command:RepoExecutableV1=[environment.SEMIO_REPO_BINARY||"repo"]):[string,string[],Omit<Environment,"SEMIO_WORKSPACE_ROOT"|"REPO_ROOT">&{SEMIO_WORKSPACE_ROOT:string;REPO_ROOT:string}]{
 const [executable,...prefix]=command;
 return [executable,[...prefix,...args],{...replacementEnvironmentV1(environment),SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root} as never];
}
