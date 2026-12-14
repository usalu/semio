"""🎡️ Build the logical native Play release command for every worker adapter."""


def release_argv(repo):
    return [str(repo), "run", "@semio-tech/semio-tech-play:build", "--tool=semio", "--configuration=release",
            "--source=snapshot", "--parallel=1", "--bail", "--skip-remote-cache", "--language=en", "--output=stream"]
