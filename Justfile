alias d := dev
alias dd := docker-dev
alias m := migrate-add



@migrate-add target:
	@sea-orm-cli migrate generate "{{target}}"

dev:
    cargo watch -qcx run 


docker-dev:
    docker compose up -d

docker-log:
    docker logs -f --tail='30' app


@generate-entities url:
	sea-orm-cli generate entity \
		--database-url {{url}} \
		--with-serde both \
		--model-extra-attributes 'serde(rename_all="camelCase")' \
		-o src/entities
