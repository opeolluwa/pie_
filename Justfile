alias d := dev
alias dd := docker-dev
alias m := migrate-add
alias dl := docker-logs 


@migrate-add target:
	@sea-orm-cli migrate generate "{{target}}"

dev:
    cargo watch -qcx run 


docker-dev:
    docker compose up 

docker-logs:
    docker logs -f --tail='30' "pie"


@generate-entities url:
	sea-orm-cli generate entity \
		--database-url {{url}} \
		--with-serde both \
		--model-extra-attributes 'serde(rename_all="camelCase")' \
		-o src/entities
